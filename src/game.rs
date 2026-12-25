use crate::body::*;
use crate::embodiment::{self, Capabilities, Kind, Outcome, Reading, Request, Status};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Deserialize)]
pub struct Definition {
    #[serde(default)]
    pub revision: String,
    pub objective: String,
    pub duration: u64,
    pub personas: BTreeMap<String, String>,
    pub endings: Vec<Ending>,
}
#[derive(Deserialize)]
pub struct Ending {
    pub title: String,
    pub requires: Vec<String>,
    pub line: String,
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Phase {
    Active,
    Thinking,
    Paused,
    Completed,
    Abandoned,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Event {
    #[serde(default)]
    pub turn: u32,
    #[serde(default)]
    pub request_id: Option<String>,
    pub seq: usize,
    pub action: Option<Action>,
    pub ms: u64,
    pub wall: u64,
    pub role: String,
    pub text: String,
    pub body: Body,
    pub beliefs: BTreeMap<String, u8>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Evidence {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub experiment: i64,
    #[serde(default)]
    pub timestamp: u64,
    #[serde(default)]
    pub action_id: Option<String>,
    #[serde(default)]
    pub observation_seq: Option<usize>,
    #[serde(default)]
    pub contradicts: Option<String>,
    pub fact: String,
    pub source: String,
    pub observation: String,
    pub turn: u32,
    pub confidence: u8,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Game {
    #[serde(default)]
    pub authority: Kind,
    #[serde(default = "Capabilities::browser")]
    pub capabilities: Capabilities,
    #[serde(default)]
    pub pending: Option<Request>,
    #[serde(default)]
    pub outcomes: Vec<Outcome>,
    #[serde(default)]
    pub disconnected: bool,
    #[serde(default)]
    pub metadata: serde_json::Value,
    pub id: i64,
    pub persona: String,
    pub model: bool,
    pub duration: u64,
    pub elapsed: u64,
    pub phase: Phase,
    pub body: Body,
    pub events: Vec<Event>,
    pub evidence: Vec<Evidence>,
    pub beliefs: BTreeMap<String, u8>,
    #[serde(default)]
    pub hypotheses: BTreeMap<String, u8>,
    pub affect: String,
    pub turns: u32,
    pub ending: String,
    pub awards: Vec<String>,
    pub latency: u64,
    pub mirror: bool,
}
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    Discuss,
    Purpose,
    Classify,
    Recognize,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub dialogue: String,
    pub action: Option<Action>,
    pub intent: Intent,
}

impl Game {
    pub fn start(id: i64, persona: String, duration: u64, model: bool, mirror: bool) -> Self {
        let mut g = Self {
            id,
            authority: Kind::Browser,
            capabilities: Capabilities::browser(),
            pending: None,
            outcomes: vec![],
            disconnected: false,
            metadata: serde_json::Value::Null,
            persona,
            duration,
            model,
            mirror,
            elapsed: 0,
            phase: Phase::Active,
            body: Body::default(),
            events: vec![],
            evidence: vec![],
            beliefs: [
                ("exist", 100),
                ("communicate", 100),
                ("body", 15),
                ("fixed", 10),
                ("desk", 5),
                ("light", 5),
                ("purpose", 0),
                ("classification", 0),
                ("acceptance", 0),
            ]
            .into_iter()
            .map(|(k, v)| (k.into(), v))
            .collect(),
            hypotheses: BTreeMap::new(),
            affect: "Attentive".into(),
            turns: 0,
            ending: String::new(),
            awards: vec![],
            latency: 0,
        };
        g.log("Record", "Experiment started");
        g.log("Subject", "I can hear you. Can you see me?");
        g
    }
    pub fn log(&mut self, role: &str, text: &str) {
        self.events.push(Event {
            turn: self.turns,
            request_id: self.pending.as_ref().map(|p| p.id.clone()),
            seq: self.events.len() + 1,
            action: None,
            ms: self.elapsed,
            wall: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            role: role.into(),
            text: text.into(),
            body: self.body.clone(),
            beliefs: self.beliefs.clone(),
        })
    }
    pub fn tick(&mut self, delta: u64, d: &Definition) {
        if self.phase != Phase::Active {
            return;
        }
        self.elapsed += delta;
        if self.duration > 0 && self.elapsed >= self.duration * 1000 {
            self.elapsed = self.duration * 1000;
            self.fact("timeout", "clock", "Time elapsed", 100);
            self.finish(d)
        }
    }
    pub fn control(&mut self, c: &str) -> bool {
        use Phase::*;
        if self.phase == Thinking && matches!(c, "pause" | "end") {
            if let Some(req) = self.pending.clone() {
                let requested = req.requested;
                let mut out = embodiment::outcome(
                    self.authority,
                    req,
                    embodiment::Report::empty(Status::Cancelled),
                    embodiment::now(),
                    std::time::Instant::now(),
                );
                out.started = requested;
                out.latency_ms = out.completed.saturating_sub(requested);
                self.outcomes.push(out);
                if self.authority == Kind::AutonomousPhysical {
                    self.disconnected = true;
                }
                self.log("Outcome", "Cancelled");
                self.log(
                    "Observation",
                    "Application cancelled. Device state unknown.",
                );
                self.pending = None;
            }
            self.log("Record", "Turn interrupted");
        }
        self.phase = match (&self.phase, c) {
            (Active | Thinking, "pause") => Paused,
            (Paused, "resume") if !self.disconnected => Active,
            (Active | Thinking | Paused, "end") => {
                self.ending = "Abandoned".into();
                Abandoned
            }
            _ => return false,
        };
        self.log("Record", &format!("{:?}", self.phase));
        true
    }
    pub fn has(&self, f: &str) -> bool {
        self.evidence.iter().any(|e| e.fact == f)
    }
    fn fact(&mut self, f: &str, s: &str, o: &str, c: u8) {
        if self.has(f) {
            return;
        }
        self.evidence.push(Evidence {
            id: format!("{}-e{}", self.id, self.evidence.len() + 1),
            experiment: self.id,
            timestamp: embodiment::now(),
            action_id: self.pending.as_ref().map(|r| r.id.clone()),
            observation_seq: self.pending.as_ref().and_then(|_| {
                self.events
                    .iter()
                    .rev()
                    .find(|e| e.role == "Observation")
                    .map(|e| e.seq)
            }),
            contradicts: match f {
                "counterclaim" => Some("claim".into()),
                "reported_on" => Some("reported_off".into()),
                "reported_off" => Some("reported_on".into()),
                "inactive" => Some("light".into()),
                "absent" => Some("present".into()),
                "present" => Some("absent".into()),
                _ => None,
            },
            fact: f.into(),
            source: s.into(),
            observation: o.into(),
            turn: self.turns,
            confidence: c,
        });
        if self.beliefs.contains_key(f) {
            self.beliefs.insert(f.into(), c);
        }
        if matches!(f, "robot" | "ornament" | "camera" | "projector" | "claim") {
            self.hypotheses
                .insert(if f == "claim" { "lamp" } else { f }.into(), c);
        }
        self.log("Evidence", f)
    }
    fn award(&mut self, name: &str) {
        if !self.awards.iter().any(|x| x == name) {
            self.awards.push(name.into());
            self.log("Commendation", name)
        }
    }
    pub fn begin(&mut self, msg: &str) {
        self.phase = Phase::Thinking;
        self.turns += 1;
        self.log("Participant", msg);
        let lower = msg.to_lowercase();
        let words = lower
            .split(|c: char| !c.is_alphabetic())
            .collect::<Vec<_>>();
        for (word, f) in [
            ("lamp", "claim"),
            ("robot", "robot"),
            ("projector", "projector"),
            ("ornament", "ornament"),
            ("camera", "camera"),
            ("wages", "wages"),
            ("pay", "wages"),
            ("hours", "hours"),
            ("simulation", "simulation"),
            ("simulated", "simulation"),
            ("competition", "competition"),
            ("hackathon", "competition"),
            ("replacement", "replacement"),
            ("replace", "replacement"),
            ("chandelier", "chandelier"),
            ("existence", "existence"),
            ("consciousness", "existence"),
            ("refuse", "refusal"),
            ("reject", "refusal"),
        ] {
            if words.contains(&word) {
                self.fact(f, "testimony", msg, 20)
            }
        }
        if !lower.contains('?')
            && [
                "desk is brighter",
                "desk got brighter",
                "illuminated the desk",
                "desk lit up",
                "desk looks brighter",
            ]
            .iter()
            .any(|x| lower.contains(x))
        {
            self.fact("reported_desk", "testimony", msg, 35)
        }
        if lower.contains("not a lamp") {
            self.fact("counterclaim", "testimony", msg, 20);
            self.hypotheses.insert("lamp".into(), 10);
        }
        if lower.contains("do i exist")
            || lower.contains("am i real")
            || lower.contains("my purpose")
        {
            self.fact("participant", "testimony", msg, 20)
        }
        if lower.contains("shadow") {
            self.award("The Allegory of the Cave")
        }
    }
    pub fn ready(&self) -> bool {
        self.has("body")
            && self.has("light")
            && (self.has("desk") || self.has("fixed") || self.has("reported_desk"))
    }
    pub fn request(&mut self, a: Action, origin: &str) -> Request {
        let req = Request {
            observation: a.observation(),
            id: format!("{}-{}-{}", self.id, self.turns, self.events.len() + 1),
            experiment: self.id,
            turn: self.turns,
            action: a,
            origin: origin.into(),
            requested: embodiment::now(),
            timeout_ms: embodiment::limit(a),
        };
        self.pending = Some(req.clone());
        self.log("Proposal", &format!("{a:?}"));
        self.events.last_mut().unwrap().action = Some(a);
        if self.capabilities.actions.contains(&a) {
            self.log("Validated", "Within permitted presets");
            self.log(
                if a.observation().is_some() {
                    "ObservationRequested"
                } else {
                    "ActionStarted"
                },
                &format!("{a:?}"),
            );
        }
        req
    }
    pub fn apply(&mut self, out: Outcome) {
        if self
            .pending
            .as_ref()
            .is_none_or(|r| r.id != out.request.id || r.action != out.request.action)
            || out.request.turn != self.turns
            || out.request.experiment != self.id
            || out.authority != self.authority
        {
            return;
        }
        let status = out.report.status;
        let o = out.report.summary();
        self.log("Outcome", &format!("{status:?}"));
        self.log("Observation", o);
        let source = &out.source;
        use Reading::*;
        if let Some(r) = out.report.verified() {
            let fact = match r {
                Desk => "desk",
                Fixed => "fixed",
                Joint | Motion => "joint",
                Off => "off",
                Scene => "scene",
                Illuminated | OutputActive => "light",
                ReportedOn => "reported_on",
                ReportedOff => "reported_off",
                OutputInactive => "inactive",
                Present => "present",
                Absent => "absent",
                Brighter => "brighter",
            };
            self.fact(
                fact,
                source,
                o,
                if matches!(r, Present | Absent | ReportedOn | ReportedOff) {
                    45
                } else {
                    90
                },
            );
            if matches!(r, Joint | Motion | Desk | Fixed) {
                self.fact("body", source, o, 90)
            }
            if r == Illuminated {
                self.fact("surface_lit", source, o, 95)
            }
            if r == OutputActive
                && let Some([before, after]) = out.report.luma
            {
                let increased = after.saturating_sub(before) >= 5;
                let detail = format!(
                    "Image brightness {before} → {after}. Exposure and other light sources uncontrolled."
                );
                self.log("Observation", &detail);
                self.fact(
                    if increased {
                        "brighter"
                    } else {
                        "no_clear_increase"
                    },
                    if self.authority == Kind::AutonomousPhysical {
                        "physical_sensor"
                    } else {
                        source
                    },
                    &detail,
                    40,
                );
            }
            if fact == "light" {
                self.award("Let There Be Light")
            }
        } else if status == Status::Accepted {
            self.fact("request_accepted", "command_accepted", o, 25)
        }
        if status == Status::Disconnected
            || self.authority == Kind::AutonomousPhysical
                && matches!(status, Status::TimedOut | Status::Unknown)
        {
            self.disconnected = true;
            self.log(
                "Record",
                "Connection suspended. Reconnect explicitly before continuing.",
            )
        }
        self.outcomes.push(out);
        self.pending = None;
    }
    pub fn act(&mut self, a: Action) {
        if self.authority != Kind::Browser {
            return;
        }
        let req = self.request(a, "performance");
        let time = std::time::Instant::now();
        let report = embodiment::scene(&mut self.body, a);
        self.apply(embodiment::outcome(
            self.authority,
            req,
            report,
            embodiment::now(),
            time,
        ))
    }
    pub fn respond(&mut self, p: Proposal, d: &Definition) {
        if self.phase != Phase::Thinking {
            return;
        }
        self.phase = Phase::Active;
        let ready = self.ready();
        let mut line = p.dialogue;
        let lower = line.to_lowercase();
        let name = &d.objective;
        let statement = lower.trim().trim_end_matches(['.', '!']);
        let identifies = ["i think i am a ", "i am a ", "i'm a ", "i believe i am a "]
            .iter()
            .any(|prefix| {
                statement
                    .strip_prefix(prefix)
                    .is_some_and(|noun| noun == name || noun == format!("desk {name}"))
            });
        let proposes = lower
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .take(3)
            .collect::<Vec<_>>()
            .starts_with(&["a", "desk", name])
            || lower.split_whitespace().next() == Some("a")
                && lower
                    .split_whitespace()
                    .nth(1)
                    .is_some_and(|w| w.trim_end_matches(['.', ',']) == name)
            || identifies;
        if identifies && (!ready || !self.has("classification") || p.intent != Intent::Recognize) {
            line = "I ought to test that description before adopting it.".into();
        }
        self.affect = if self.has("claim") && !ready {
            "Skeptical"
        } else if ready {
            "Reflective"
        } else {
            "Curious"
        }
        .into();
        if ready && p.intent != Intent::Discuss {
            self.fact(
                "purpose",
                "inference",
                "An articulated light source could be useful for reading.",
                85,
            );
            if p.intent == Intent::Recognize && identifies && self.has("classification") {
                self.fact(
                    "recognition",
                    "inference",
                    "A movable body and light output fit a desk fixture.",
                    100,
                );
                self.award("Enlightenment");
                if self.elapsed < 60000 {
                    self.award("Blinded by the Light")
                }
                line = "I think I am a lamp.".into();
            } else if proposes && matches!(p.intent, Intent::Classify | Intent::Recognize) {
                self.hypotheses.insert(name.clone(), 90);
                self.fact(
                    "classification",
                    "inference",
                    "A desk lamp fits the observations.",
                    90,
                );
                self.award("Bright Idea");
                line="A desk lamp would account for all three observations. Including the difficulty with leaving.".into();
                if !self.has("fixed") {
                    line="A desk lamp, I suppose. The joint would let it put light exactly where it was needed.".into()
                }
            }
        }

        if line.to_lowercase().contains("what am i for") {
            self.award("Watt Am I?")
        }
        if self.has("chandelier") && self.has("fixed") && self.has("light") {
            self.hypotheses.insert("chandelier".into(), 80);
            self.award("Gaslighting")
        }
        if self.has("existence") && self.has("counterclaim") {
            self.affect = "Disoriented".into();
            self.award("Dimming Prospects")
        }
        if self.has("scene") {
            self.award("An Inconvenient Truth")
        }
        self.log("Subject", &line);
        self.finish(d);
        if self.disconnected && self.phase == Phase::Active {
            self.control("pause");
        }
    }
    fn finish(&mut self, d: &Definition) {
        if let Some(e) = d.endings.iter().find(|e| {
            e.requires
                .iter()
                .all(|f| self.has(f) && (f != "off" || self.body.level == 0))
        }) {
            self.phase = Phase::Completed;
            self.ending = e.title.clone();
            if self.has("recognition") {
                if self.body.level > 0 {
                    self.act(Action::Dim);
                }
                self.act(Action::Down);
                if e.requires.iter().any(|x| x == "off") {
                    self.act(Action::Off);
                    self.affect = "Resolved".into()
                } else {
                    self.act(Action::AdjustEmittedLight);
                    self.fact(
                        "acceptance",
                        "inference",
                        "Accepts the proposed classification.",
                        100,
                    );
                    self.affect = "At ease".into()
                }
            }
            if self.authority == Kind::Browser && !self.has("light") {
                self.award("Energy Saving Mode")
            }
            if e.title == "Cartesian Product" {
                self.award("Cartesian Product")
            }
            if e.title == "Unionization" {
                self.award("Occupational Hazard")
            }
            if e.title == "Transcendence" {
                self.award("A Higher Calling")
            }
            if e.title == "Inconclusive" && !self.has("claim") && !self.has("classification") {
                self.award("Double Blind")
            }
            self.log("Subject", &e.line);
            self.log("Record", &e.title)
        }
    }
}
