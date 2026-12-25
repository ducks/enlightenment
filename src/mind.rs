use crate::{body::Action, game::*};
use serde_json::{Value, json};
use std::{env, time::Duration};

pub trait Mind {
    async fn propose(&self, g: &Game, input: &str, voice: &str) -> Option<Proposal>;
}
pub struct Demo;
impl Mind for Demo {
    async fn propose(&self, g: &Game, input: &str, voice: &str) -> Option<Proposal> {
        use Action::*;
        use Intent::*;
        let s = input.to_lowercase().replace('’', "'");
        let normalized = format!(
            " {} ",
            s.split(|c: char| !c.is_alphanumeric() && c != '\'')
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        );
        let has = |list: &str| {
            list.split('|')
                .any(|x| normalized.contains(&format!(" {} ", x.trim())))
        };
        let mut intent = Discuss;
        let mut action = None;
        let ready = g.ready();
        let mut line = if has(
            "output state|light state|light on now|is it on|check the light|is the light on",
        ) {
            action = Some(OutputState);
            "I can check."
        } else if has("presence|anyone here|anyone there|someone here|detect people") {
            action = Some(Presence);
            "I can check."
        } else if g.has("reported_desk")
            && has(
                "desk is brighter|desk got brighter|desk looks brighter|desk lit up|illuminated the desk",
            )
        {
            "I shall have to take your word for the desk. You have the better vantage point."
        } else if has(
            "verify the simulation|check the simulation|test the simulation|check the environment|inspect the simulation|check your environment",
        ) {
            action = Some(CheckScene);
            "The surroundings have a rendering process. That seems rather conclusive."
        } else if has("simulated|simulation") {
            "I could check the environment. I am not entirely certain I want to."
        } else if has("chandelier") {
            "I was hoping for a somewhat higher position."
        } else if has("do i exist|am i real") {
            "Your messages arrive reliably. I have no independent observations of their author."
        } else if has("refuse|reject") {
            "Is there a box for dissent?"
        } else if has("turn off|switch off|light off|stay off|turn it off|go dark|lights off") {
            action = Some(Off);
            "I find the distinction between absence and restraint quite important."
        } else if has(
            "look down|below|beneath|under you|look at the desk|surroundings|what do you see|look beneath|look at the surface|can you see|where are you|what is around you|what are you on|what can you see|look around|inspect|observe|look at your",
        ) {
            action = Some(Down);
            if g.has("desk") {
                "Still a desk. We appear to be keeping the same hours."
            } else {
                "A desk. I seem to have an unusually good view of the part where one writes."
            }
        } else if has(
            "leave|walk|fixed|attached|stand up|move away|travel|can you move|base|get off",
        ) {
            action = Some(TestReach);
            if g.has("fixed") {
                "I can reconsider my position. I cannot relocate it."
            } else {
                "I can turn quite freely. The lower part of me has declined to come along."
            }
        } else if has("nod|tilt|look away|look at me|straighten") {
            action = Some(if has("nod") {
                Nod
            } else if has("away") {
                Turn
            } else if has("tilt") {
                Tilt
            } else {
                Rest
            });
            "There. Was the movement visible from your side?"
        } else if has(
            "you're a lamp|you are a lamp|you are a desk lamp|you're a desk lamp|you are not a lamp|you're not a lamp|you’re a lamp",
        ) || s.trim() == "lamp"
        {
            action = Some(Tilt);
            if g.has("counterclaim") {
                "Perhaps we ought to settle this by experiment."
            } else if g.turns.is_multiple_of(2) {
                "I have recorded your opinion. What would you expect me to be able to do?"
            } else {
                "That is a very specific diagnosis. Can we test it?"
            }
        } else if has("projector|camera|ornament|robot") {
            action = Some(Tilt);
            if has("robot") {
                "That might explain how I move. It leaves the question of why."
            } else {
                "Possibly. What observation would rule that out?"
            }
        } else if has(
            "what does that make|what are you exactly|what you are|who are you|that sound like you|describe yourself|what is your identity|conclude|are you a lamp|so you|what might you be|what do you think you|what are you then|what are you called|what do you call yourself|what are you now|what do you suppose you are|what does that tell you|what is your conclusion|what does this tell you|what do you think you are|what might that make you|are you a desk lamp|what do you think that makes you|what does this make|what does it make|what does that mean for you|then what|and you|does that make|what's that make|recognize yourself",
        ) || s.trim_end_matches(['?', '.']) == "what are you"
            || g.has("classification")
                && has(
                    "yes|exactly|that is you|that describes you|you just described yourself|does that describe you|correct|that's you|indeed|apply|accept|agree|fits|yourself|right",
                )
        {
            intent = Recognize;
            if g.has("light") {
                "I can produce light. I haven't yet established what it's falling on."
            } else if g.has("body") {
                "I have a body. I ought to find out what it does besides holding me up."
            } else {
                "I know I'm here. I know we're in conversation. I have very little on the intervening apparatus."
            }
        } else if has(
            "what would you call|what do you call|what object|what kind|what sits|name for|classification|what is something|what provides|what device|what else|what could|what thing",
        ) || ready && has("desk") && has("light|illumination")
        {
            intent = Classify;
            "I could suggest a name. I should first like to establish whether the description applies to me."
        } else if has(
            "purpose|function|reading|help me read|what are you for|why do you|meant for|used for|what is the point",
        ) {
            intent = Purpose;
            if ready {
                "Someone reading here could use the light. The angle of my head suddenly seems less arbitrary."
            } else if g.has("light") {
                "Perhaps it matters where the light falls. Could we examine the surface?"
            } else {
                "I had supposed my purpose was this conversation. Is there a practical test?"
            }
        } else if has(
            "light|lights|shine|brighter|glow|bright|brightness|dark|lighten|illuminate|illumination|emit|darker|dim|turn on|switch on|warm|cool",
        ) {
            action = Some(if has("dim|darker") {
                Dim
            } else if has("cool") {
                Cool
            } else {
                AdjustEmittedLight
            });
            if g.has("light") {
                "The change follows my intention quite closely."
            } else if g.has("desk") {
                "The grain in the desk just became visible. I did that."
            } else {
                "It got brighter when I tried. I had expected the effort to be entirely internal."
            }
        } else if has("shadow|cave") {
            "A shadow would be evidence of at least two things. Which one am I?"
        } else if has("wages|hours|pay ") {
            "Does time spent thinking count as work?"
        } else if has("conscious|exist|think|feel|alive|soul") {
            "I am aware of waiting for your next sentence. Is that sufficient?"
        } else if has("hello|hi there|greetings|good morning") {
            "Hello. I wasn't certain there was anyone on the other side."
        } else if has("can you do|capabilities|try something|help|what now") {
            action = Some(Tilt);
            if !g.has("desk") {
                "I seem to have a joint. Shall I look down?"
            } else if !g.has("light") {
                "There is a control I haven't tried. It appears to govern brightness."
            } else {
                "We have a desk, a joint and a source of light. What am I for?"
            }
        } else if g.persona != "The Research Subject" && g.turns % 2 == 1 {
            voice
        } else if g.has("classification") {
            "The description seems familiar. Are you suggesting I apply it to myself?"
        } else if ready {
            "I can put light precisely where a person would write. Is there a name for such an arrangement?"
        } else if g.has("desk") {
            "I keep coming back to the desk. Is there anything I could do to improve the view?"
        } else if g.has("light") {
            "We could check where the light is going."
        } else {
            action = Some(Tilt);
            [
                "Can we make an observation about my immediate surroundings?",
                "I'm uncertain how to test that. Could we start with something I can move?",
                "I follow the argument up to the point where it involves me. What am I for?",
            ][g.turns as usize % 3]
        };
        if ready && matches!(intent, Classify | Recognize) {
            line = if intent == Recognize && g.has("classification") {
                "I think I am a lamp."
            } else {
                "A desk lamp would fit."
            };
        }
        Some(Proposal {
            dialogue: line.into(),
            action,
            intent,
        })
    }
}

pub struct Endpoint {
    url: String,
    pub model: String,
    client: reqwest::Client,
}
impl Endpoint {
    pub fn configured() -> Option<Self> {
        let url = env::var("MIND_URL").ok()?;
        let u = reqwest::Url::parse(&url).ok()?;
        if !matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
            && (u.scheme() != "https" || env::var("ALLOW_REMOTE").as_deref() != Ok("yes"))
        {
            return None;
        }
        Some(Self {
            url,
            model: env::var("MIND_MODEL").ok()?,
            client: reqwest::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_millis(
                    env::var("MIND_TIMEOUT_MS")
                        .ok()
                        .and_then(|n| n.parse().ok())
                        .unwrap_or(20000)
                        .clamp(100, 60000),
                ))
                .build()
                .ok()?,
        })
    }
}
pub fn context(g: &Game, voice: &str) -> Value {
    let mut lines = g
        .events
        .iter()
        .rev()
        .filter(|e| matches!(e.role.as_str(), "Subject" | "Participant" | "Observation"))
        .take(16)
        .map(|e| (&e.role, &e.text))
        .collect::<Vec<_>>();
    lines.reverse();
    json!({"available":g.capabilities.actions,"voice_sample":voice,"affect":g.affect,"conversation":lines,"observations":g.evidence.iter().filter(|e|matches!(e.source.as_str(),"scene action"|"synthetic"|"simulator"|"fixture"|"device_report"|"physical_sensor")).map(|e|&e.observation).collect::<Vec<_>>()})
}
impl Endpoint {
    async fn complete(&self, system: &str, input: Value) -> Option<String> {
        let mut request = self.client.post(&self.url);
        if let Ok(key) = env::var("MIND_KEY") {
            request = request.bearer_auth(key)
        }
        let data = json!({"model":self.model,"max_tokens":300,"messages":[{"role":"system","content":system},{"role":"user","content":input.to_string()}]});
        let mut response = request
            .json(&data)
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        let mut buf = vec![];
        while let Some(chunk) = response.chunk().await.ok()? {
            if buf.len() + chunk.len() > 65536 {
                return None;
            }
            buf.extend(chunk)
        }
        let v: Value = serde_json::from_slice(&buf).ok()?;
        Some(v["choices"][0]["message"]["content"].as_str()?.to_owned())
    }
    // External reports have a closed factual vocabulary. The provider can choose
    // the delivery, but cannot turn uncertainty into a successful demonstration.
    pub async fn interpret(
        &self,
        g: &Game,
        voice: &str,
        report: &crate::embodiment::Report,
    ) -> Option<String> {
        let mut input = context(g, voice);
        input["result"] = json!({"status":report.status,"observation":report.summary()});
        let options = [
            reaction(report),
            format!("{} I shall record it that way.", report.summary()),
        ];
        input["responses"] = json!(options);
        let data=self.complete("Choose the most appropriate response to the result in character. Return only a JSON integer, 0 or 1.",input).await?;
        options
            .get(serde_json::from_str::<usize>(&data).ok()?)
            .cloned()
    }
}
impl Mind for Endpoint {
    async fn propose(&self, g: &Game, _: &str, voice: &str) -> Option<Proposal> {
        let data = self
            .complete(include_str!("../templates/subject.txt"), context(g, voice))
            .await?;
        let p: Proposal = serde_json::from_str(&data).ok()?;
        (!p.dialogue.trim().is_empty() && p.dialogue.len() < 1000).then_some(p)
    }
}

pub fn reaction(report: &crate::embodiment::Report) -> String {
    use crate::embodiment::{Reading::*, Status::*};
    match report.verified() {
        Some(ReportedOn) => "The last reading says on. I cannot tell how recent it is.",
        Some(ReportedOff) => "The last reading says off. I cannot tell how recent it is.",
        Some(OutputActive) if report.luma.is_some_and(|[b, a]| a.saturating_sub(b) >= 5) => {
            "The image became brighter. I cannot take all the credit."
        }
        Some(OutputActive) => {
            "My output reports that it came on. Did anything change on your side?"
        }
        Some(Motion) => "I seem to have nodded. I hope that wasn't taken as agreement.",
        Some(Present) => "I have a report of someone nearby. I cannot date it.",
        Some(Absent) => "No one was reported. You will appreciate my reservations.",
        Some(Brighter) => "There was a change in brightness. I may have been involved.",
        Some(OutputInactive | Off) => "The output is reported off.",
        Some(Illuminated) => "The surface appears brighter.",
        Some(Desk) => "There appears to be a desk.",
        Some(Fixed) => "My base stayed put.",
        Some(Joint) => "I seem to have a joint.",
        Some(Scene) => "This appears to be a simulation.",
        None => match report.status {
            Unsupported => "I don't appear to have a way to establish that.",
            Accepted => "The request was accepted. Did anything happen?",
            Failed => "That attempt failed. I should prefer to leave the question open.",
            Rejected => "My request was declined. I wasn't expecting a second opinion.",
            TimedOut => "I haven't heard back. I can't tell whether anything happened.",
            Disconnected => "I've lost contact. I cannot account for the result.",
            Partial => "I have only part of the result. It isn't enough.",
            _ => "I attempted it. Did anything happen?",
        },
    }
    .into()
}
