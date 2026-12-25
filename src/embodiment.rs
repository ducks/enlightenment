//! The wire carries observations, never game facts or arbitrary service names.
use crate::body::{Action, Body, SyntheticScene};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    env,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{process::Command, time::timeout};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    #[default]
    Browser,
    Mock,
    AutonomousSdkSimulator,
    AutonomousNativeSimulator,
    AutonomousPhysical,
}
use Kind::*;
impl Kind {
    pub fn parse(s: &str) -> Result<Self, String> {
        serde_json::from_value(json!(s)).map_err(|_| "Unknown embodiment".into())
    }
    pub fn external(self) -> bool {
        !matches!(self, Browser | Mock)
    }
    pub fn label(self) -> String {
        json!(self).as_str().unwrap().into()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Completed,
    Accepted,
    Partial,
    Unsupported,
    Rejected,
    TimedOut,
    Cancelled,
    Disconnected,
    Failed,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reading {
    Desk,
    Fixed,
    Joint,
    Off,
    Illuminated,
    Scene,
    OutputActive,
    ReportedOn,
    ReportedOff,
    OutputInactive,
    Motion,
    Present,
    Absent,
    Brighter,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub status: Status,
    #[serde(default)]
    pub reading: Option<Reading>,
    #[serde(default)]
    pub level: Option<u8>,
    #[serde(default)]
    pub luma: Option<[u8; 2]>,
}
impl Report {
    pub fn empty(status: Status) -> Self {
        Self {
            status,
            reading: None,
            level: None,
            luma: None,
        }
    }
    pub fn verified(&self) -> Option<Reading> {
        (self.status == Status::Completed)
            .then_some(self.reading)
            .flatten()
    }
    pub fn summary(&self) -> &'static str {
        use Reading::*;
        match self.verified() {
            Some(ReportedOn) => "Latest output report was on. Age unknown.",
            Some(ReportedOff) => "Latest output report was off. Age unknown.",
            Some(Desk) => "Head lowers toward a flat writing surface.",
            Some(Fixed) => "Arm turns. Base remains fixed to the desk.",
            Some(Joint) => "Head pivots at the joint.",
            Some(Scene) => "Environment reports a browser-rendered scene.",
            Some(Off) => "Output is off.",
            Some(Illuminated) => "Emitted light illuminates the writing surface.",
            Some(OutputActive) => {
                "The output reported active. Its effect on the surroundings is unknown."
            }
            Some(OutputInactive) => "The output reported inactive.",
            Some(Motion) => "A nod was reported complete.",
            Some(Present) => "Presence was reported. The age of the reading is unknown.",
            Some(Absent) => "No presence was reported. Reading age unknown.",
            Some(Brighter) => "A relative brightness increase was reported. Cause unknown.",
            None => match self.status {
                Status::Accepted => "Request accepted. Execution unconfirmed.",
                Status::Unsupported => "No supported way to perform this test.",
                Status::TimedOut => "No result within the allotted interval.",
                Status::Disconnected => "Connection lost. Last state unknown.",
                Status::Partial => "Partial result. Effect unconfirmed.",
                Status::Rejected => "Request declined.",
                Status::Cancelled => "Application cancelled. Device state unknown.",
                Status::Failed => "The attempt failed. No effect established.",
                _ => "No confirming observation.",
            },
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
pub enum Observation {
    Presence,
    OutputState,
    Scene,
}
impl Action {
    pub fn observation(self) -> Option<Observation> {
        match self {
            Action::Presence => Some(Observation::Presence),
            Action::OutputState => Some(Observation::OutputState),
            Action::CheckScene => Some(Observation::Scene),
            _ => None,
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Request {
    #[serde(default)]
    pub observation: Option<Observation>,
    pub id: String,
    pub experiment: i64,
    pub turn: u32,
    pub action: Action,
    pub origin: String,
    pub requested: u64,
    pub timeout_ms: u64,
}
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Outcome {
    pub request: Request,
    pub authority: Kind,
    pub started: u64,
    pub completed: u64,
    pub latency_ms: u64,
    pub source: String,
    pub report: Report,
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
pub fn limit(a: Action) -> u64 {
    let (name, default) = if a.observation().is_some() {
        ("OBSERVATION_TIMEOUT_MS", 3000)
    } else {
        ("ACTION_TIMEOUT_MS", 7000)
    };
    env::var(name)
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(default)
        .clamp(50, 30000)
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    pub actions: Vec<Action>,
    #[serde(default)]
    pub confirms_light: bool,
    #[serde(default)]
    pub say: bool,
    #[serde(default)]
    pub listen: bool,
    #[serde(default)]
    pub luma: bool,
}
impl Capabilities {
    pub fn browser() -> Self {
        Self {
            actions: Body::default().capabilities().to_vec(),
            confirms_light: true,
            ..Default::default()
        }
    }
    pub fn registry(&self, kind: Kind) -> Value {
        let mut actions = Self::browser().actions;
        actions.extend([Action::Presence, Action::OutputState]);
        let mut list = vec![];
        for a in actions {
            let available = self.actions.contains(&a);
            let light = matches!(a, Action::AdjustEmittedLight | Action::Cool | Action::Dim);
            let quality = match kind {
                Browser => "synthetic",
                Mock => "fixture",
                AutonomousPhysical if a == Action::Presence => "sensor report",
                AutonomousPhysical => "device report",
                _ => "simulator report",
            };
            let parameters = match (kind.external(), a) {
                (true, Action::Dim) => "warm 1/5 · 3s",
                (true, Action::Cool) => "white 3/5 · 3s",
                (true, Action::AdjustEmittedLight) => "warm 3/5 · 3s",
                _ if a.observation().is_some() => "read only",
                _ => "fixed preset",
            };
            list.push(json!({
                "operation":a,"available":available,"enabled":available,
                "permission_required":kind==AutonomousPhysical,
                "can_confirm":available&&(!light||self.confirms_light),
                "quality":quality,"cancel_device":false,"parameters":parameters,
                "diagnostic":if available{""}else{"No enabled mapping or service"}
            }))
        }
        json!({"operations":list,"speech_output":self.say,"speech_input":self.listen,"aggregate_luma":self.luma,"camera_frames":false,"device_stop":false})
    }
}
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub action: Action,
    pub report: Report,
    #[serde(default)]
    pub delay_ms: u64,
}
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub capabilities: Capabilities,
    pub steps: Vec<Step>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    version: u8,
    id: String,
    kind: Kind,
    report: Report,
    capabilities: Option<Capabilities>,
    text: Option<String>,
}
fn validate(data: &[u8], id: &str, kind: Kind) -> Option<Reply> {
    let r: Reply = serde_json::from_slice(data).ok()?;
    (r.id == id && r.kind == kind && r.version == 1).then_some(r)
}
async fn rpc(kind: Kind, id: &str, op: Value) -> Option<Reply> {
    let mut cmd = Command::new("bridge/autonomous/.venv/bin/python");
    cmd.args(["-I", "bridge/autonomous/bridge.py", "rpc"])
        .kill_on_drop(true)
        .env_remove("MIND_KEY")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    use tokio::io::AsyncWriteExt;
    let mut child = cmd.spawn().ok()?;
    child
        .stdin
        .take()?
        .write_all(
            &serde_json::to_vec(&json!({"version":1,"id":id,"kind":kind,"operation":op})).ok()?,
        )
        .await
        .ok()?;
    let out = child.wait_with_output().await.ok()?;
    if !out.status.success() || out.stdout.len() > 8192 {
        return None;
    }
    validate(&out.stdout, id, kind)
}
pub async fn speech(kind: Kind, text: Option<&str>) -> Result<Option<String>, String> {
    let op = match text {
        Some(t) => json!({"say":t}),
        None => json!("listen"),
    };
    let r = timeout(Duration::from_secs(16), rpc(kind, "voice", op))
        .await
        .ok()
        .flatten()
        .filter(|r| r.report.status == Status::Completed)
        .ok_or("Speech unavailable or interrupted")?;
    Ok(r.text)
}
#[derive(Clone)]
pub struct Apparatus {
    pub kind: Kind,
    pub caps: Capabilities,
    pub steps: Vec<Step>,
}
impl Apparatus {
    pub async fn connect(kind: Kind) -> Result<Self, String> {
        let mut steps = vec![];
        let caps = match kind {
            Browser => Capabilities::browser(),
            Mock => {
                let path = env::var("MOCK_FIXTURE").unwrap_or("experiments/failure.json".into());
                let f: Fixture =
                    serde_json::from_slice(&std::fs::read(path).map_err(|_| "Missing fixture")?)
                        .map_err(|_| "Invalid mock fixture")?;
                steps = f.steps;
                f.capabilities
            }
            _ => timeout(
                Duration::from_secs(6),
                rpc(kind, "connect", json!("capabilities")),
            )
            .await
            .ok()
            .flatten()
            .filter(|r| r.report.status == Status::Completed)
            .and_then(|r| r.capabilities)
            .ok_or(
                "Apparatus unavailable. Check SDK installation, target identity and permissions.",
            )?,
        };
        Ok(Self { kind, caps, steps })
    }
    pub async fn resolve(&self, request: Request, index: usize, body: &mut Body) -> Outcome {
        let a = request.action;
        let started = now();
        let time = Instant::now();
        let result = async {
            if !self.caps.actions.contains(&a) {
                return Report::empty(Status::Unsupported);
            }
            match self.kind {
                Browser => return scene(body, a),
                Mock => {
                    if let Some(step) = self.steps.get(index).filter(|s| s.action == a) {
                        tokio::time::sleep(Duration::from_millis(step.delay_ms)).await;
                        if let Some(r) = step.report.verified() {
                            match r {
                                Reading::OutputInactive | Reading::Off => body.level = 0,
                                Reading::OutputActive | Reading::Illuminated => {
                                    if let Some(level) = step.report.level {
                                        body.level = level.min(5) * 20
                                    }
                                }
                                Reading::Motion | Reading::Joint | Reading::Desk => body.pose = a,
                                _ => {}
                            }
                        }
                        return step.report.clone();
                    }
                }
                _ => {
                    if let Some(reply) = rpc(self.kind, &request.id, json!(a)).await {
                        let mut report = reply.report;
                        if let Some(r) = report.reading
                            && !matches!(
                                (a, r),
                                (Action::Nod, Reading::Motion)
                                    | (
                                        Action::OutputState,
                                        Reading::ReportedOn | Reading::ReportedOff
                                    )
                                    | (Action::Presence, Reading::Present | Reading::Absent)
                                    | (
                                        Action::AdjustEmittedLight | Action::Dim | Action::Cool,
                                        Reading::OutputActive
                                    )
                            )
                        {
                            report = Report::empty(Status::Unknown)
                        }
                        if report.level.is_some_and(|n| !(1..=5).contains(&n))
                            || (report.luma.is_some()
                                && (!self.caps.luma
                                    || report.verified() != Some(Reading::OutputActive)))
                        {
                            return Report::empty(Status::Unknown);
                        }
                        return report;
                    }
                }
            }
            Report::empty(if self.kind == Mock {
                Status::Unknown
            } else {
                Status::Disconnected
            })
        };
        let report = timeout(Duration::from_millis(request.timeout_ms), result)
            .await
            .unwrap_or_else(|_| Report::empty(Status::TimedOut));
        outcome(self.kind, request, report, started, time)
    }
}
pub fn outcome(
    authority: Kind,
    request: Request,
    report: Report,
    started: u64,
    time: Instant,
) -> Outcome {
    let source = match authority {
        Browser => "synthetic",
        Mock => "fixture",
        AutonomousPhysical if request.action == Action::Presence => "physical_sensor",
        AutonomousPhysical => "device_report",
        _ => "simulator",
    };
    Outcome {
        request,
        authority,
        started,
        completed: now(),
        latency_ms: time.elapsed().as_millis() as u64,
        source: source.into(),
        report,
    }
}
pub fn scene(body: &mut Body, a: Action) -> Report {
    match body.perform(a) {
        Ok(reading) => Report {
            status: Status::Completed,
            reading: Some(reading),
            level: None,
            luma: None,
        },
        Err(_) => Report::empty(Status::Unsupported),
    }
}

#[cfg(test)]
mod protocol_tests {
    use super::*;
    #[test]
    fn reply_is_bound_to_request_and_condition() {
        let reply = json!({"version":1,"kind":AutonomousSdkSimulator,"id":"test","report":{"status":"accepted"}});
        let bytes = serde_json::to_vec(&reply).unwrap();
        assert!(validate(&bytes, "test", AutonomousSdkSimulator).is_some());
        assert!(validate(&bytes, "test", AutonomousPhysical).is_none());
        assert!(validate(&bytes, "other", AutonomousSdkSimulator).is_none());
        assert!(validate(b"garbage", "test", AutonomousSdkSimulator).is_none());
    }
}
