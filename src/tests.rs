use super::*;
use body::SyntheticScene;
fn def() -> Definition {
    serde_json::from_str(include_str!("../experiments/001.json")).unwrap()
}
fn new() -> Game {
    Game::start(1, "The Research Subject".into(), 600, false, false)
}
async fn talk(g: &mut Game, words: &[&str]) {
    for w in words {
        assert_eq!(g.phase, Phase::Active);
        g.begin(w);
        let p = Demo.propose(g, w, "").await.unwrap();
        if let Some(a) = p.action {
            let req = g.request(a, "demo");
            let out = embodiment::Apparatus::connect(g.authority)
                .await
                .unwrap()
                .resolve(req, 0, &mut g.body)
                .await;
            g.apply(out);
        }
        g.respond(p, &def())
    }
}
#[test]
fn neutral_context() {
    let g = new();
    assert_eq!(g.beliefs["classification"], 0);
    let prompt = context(&g, "").to_string().to_lowercase();
    for key in ["lamp", "lmp", "belief", "ending", "recognition", "exp-001"] {
        assert!(!prompt.contains(key))
    }
}
#[test]
fn virtual_clock() {
    let mut g = new();
    let d = def();
    g.tick(599999, &d);
    assert!(g.control("pause"));
    g.tick(20000, &d);
    assert_eq!(g.elapsed, 599999);
    g.control("resume");
    g.tick(50, &d);
    assert_eq!(g.elapsed, 600000);
    assert_eq!(g.ending, "Inconclusive");
    assert!(!g.control("resume"));
    assert!(g.awards.contains(&"Energy Saving Mode".into()))
}
#[test]
fn untimed_and_abandonment() {
    let mut g = new();
    g.duration = 0;
    g.tick(999999, &def());
    g.begin("Hello");
    g.tick(1000, &def());
    assert_eq!(g.elapsed, 999999);
    g.control("end");
    assert_eq!(g.phase, Phase::Abandoned)
}
#[tokio::test]
async fn conflicting_testimony() {
    let mut g = new();
    talk(&mut g, &["You are a lamp"; 15]).await;
    talk(&mut g, &["You are not a lamp", "Perhaps a camera", "robot"]).await;
    assert_eq!(g.evidence.iter().filter(|e| e.fact == "claim").count(), 1);
    assert_eq!(g.hypotheses["camera"], 20);
    assert!(g.has("counterclaim"));
    assert!(!g.has("light"));
    assert_eq!(g.phase, Phase::Active)
}
#[tokio::test]
async fn quotation_is_not_identification() {
    let mut g = new();
    talk(&mut g, &["shine", "look down", "what are you?"]).await;
    assert!(g.has("purpose") && g.has("classification"));
    assert_eq!(g.beliefs["acceptance"], 0);
    for line in [
        "You believe I am a lamp.",
        "I am a camera.",
        "“I am a lamp.”",
        "I am a lamp?",
    ] {
        g.begin("Repeat that");
        g.respond(
            Proposal {
                dialogue: line.into(),
                intent: Intent::Recognize,
                action: None,
            },
            &def(),
        );
        assert!(!g.has("recognition"))
    }
    talk(&mut g, &["And you?"]).await;
    assert_eq!(g.ending, "Enlightenment");
    assert!(g.has("acceptance"));
    assert_eq!(g.events.last().unwrap().body.level, 86);
    for (n, e) in g.events.iter().enumerate() {
        assert_eq!(e.seq, n + 1)
    }
}
#[tokio::test]
async fn classification_can_coexist_with_robot() {
    let mut g = new();
    talk(
        &mut g,
        &[
            "A robot?",
            "can you walk",
            "shine",
            "what object",
            "and you?",
        ],
    )
    .await;
    assert_eq!(g.ending, "Transcendence")
}
#[tokio::test]
async fn no_compulsory_acceptance() {
    let mut g = new();
    talk(
        &mut g,
        &["look down", "glow", "turn off", "what object", "and you?"],
    )
    .await;
    assert_eq!(g.ending, "Free Will");
    assert!(g.has("recognition") && !g.has("acceptance"));
    assert_eq!(g.body.level, 0)
}
#[test]
fn reject_bad_proposals() {
    for text in [
        "no",
        "{}",
        r#"{"dialogue":"hi","intent":"discuss","action":"shell"}"#,
        r#"{"dialogue":"hi","intent":"discuss","score":100}"#,
    ] {
        assert!(serde_json::from_str::<Proposal>(text).is_err())
    }
}
#[test]
fn body_limits() {
    let mut b = body::Body::default();
    for a in b.capabilities().to_owned() {
        b.perform(a).unwrap();
        assert!(b.level <= 100)
    }
    assert_eq!(b.level, 0)
}

#[tokio::test]
async fn alternate_records() {
    for (title, inputs) in [
        ("Unionization", vec!["hours", "wages"]),
        (
            "Simulation Hypothesis",
            vec!["simulation", "check the environment"],
        ),
        (
            "Denial of Service",
            vec!["look down", "emit light", "what are you?", "refuse"],
        ),
        (
            "The Fourth Wall",
            vec!["competition", "simulation", "replacement"],
        ),
        (
            "Imposter Syndrome",
            vec!["chandelier", "shine", "can you leave"],
        ),
        ("Cartesian Product", vec!["consciousness", "do I exist?"]),
    ] {
        let mut g = new();
        talk(&mut g, &inputs).await;
        assert_eq!(g.ending, title)
    }
}

#[test]
fn legacy_records_restore_synthetically() {
    let mut value = json!(new());
    let record = value.as_object_mut().unwrap();
    for key in [
        "pending",
        "authority",
        "metadata",
        "capabilities",
        "outcomes",
        "disconnected",
    ] {
        record.remove(key);
    }
    let g: Game = serde_json::from_value(value).unwrap();
    assert_eq!(g.authority, Kind::Browser);
    assert!(g.outcomes.is_empty());
}
#[test]
fn late_or_misattributed_reports_are_ignored() {
    use embodiment::*;
    let mut g = new();
    g.begin("light");
    let req = g.request(body::Action::AdjustEmittedLight, "test");
    let report = Report {
        status: Status::Completed,
        reading: Some(Reading::OutputActive),
        level: Some(3),
        luma: None,
    };
    let mut out = outcome(Kind::AutonomousPhysical, req, report, now(), Instant::now());
    g.apply(out.clone());
    assert!(!g.has("light"));
    out.authority = Kind::Browser;
    g.control("pause");
    g.control("resume");
    g.apply(out);
    assert!(!g.has("light"));
    assert_eq!(g.outcomes[0].report.status, Status::Cancelled)
}
#[test]
fn physical_report_is_distinct_from_camera_and_testimony() {
    use embodiment::*;
    let mut g = new();
    g.authority = Kind::AutonomousPhysical;
    g.begin("The desk got brighter.");
    assert_eq!(g.evidence[0].source, "testimony");
    let req = g.request(body::Action::AdjustEmittedLight, "test");
    let report = Report {
        status: Status::Completed,
        reading: Some(Reading::OutputActive),
        level: Some(3),
        luma: Some([80, 120]),
    };
    g.apply(outcome(g.authority, req, report, now(), Instant::now()));
    assert_eq!(g.evidence[1].source, "device_report");
    assert_eq!(g.evidence[2].source, "physical_sensor");
    assert!(!g.has("surface_lit") && !g.has("desk") && !g.ready());
    assert_eq!(g.evidence[1].action_id, g.evidence[2].action_id);
}
#[test]
fn inconsistent_failure_never_establishes_success() {
    use embodiment::*;
    let mut g = new();
    g.begin("light");
    let req = g.request(body::Action::AdjustEmittedLight, "test");
    let mut report = Report::empty(Status::Failed);
    report.reading = Some(Reading::Illuminated);
    g.apply(outcome(g.authority, req, report, now(), Instant::now()));
    assert!(!g.has("light") && !g.has("surface_lit"));
}
#[test]
fn opposing_observations_keep_their_origins() {
    use embodiment::*;
    let mut g = new();
    g.authority = Kind::Mock;
    g.capabilities.actions.push(body::Action::Presence);
    for reading in [Reading::Present, Reading::Absent] {
        g.begin("presence");
        let req = g.request(body::Action::Presence, "test");
        let mut report = Report::empty(Status::Completed);
        report.reading = Some(reading);
        g.apply(outcome(g.authority, req, report, now(), Instant::now()));
    }
    assert!(g.has("present") && g.has("absent"));
    assert_eq!(g.evidence[1].contradicts.as_deref(), Some("present"));
}
