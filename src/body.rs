use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    CheckScene,
    Presence,
    OutputState,
    Down,
    Turn,
    Tilt,
    Nod,
    Rest,
    TestReach,
    AdjustEmittedLight,
    Dim,
    Cool,
    Off,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Body {
    pub pose: Action,
    pub level: u8,
    pub cool: bool,
}
impl Default for Body {
    fn default() -> Self {
        Self {
            pose: Action::Rest,
            level: 0,
            cool: false,
        }
    }
}

pub trait SyntheticScene {
    fn capabilities(&self) -> &[Action];
    fn perform(&mut self, a: Action) -> Result<crate::embodiment::Reading, &'static str>;
}
// Authoritative scene model. The browser renders the same state used by headless tests.
impl SyntheticScene for Body {
    fn capabilities(&self) -> &[Action] {
        use Action::*;
        &[
            CheckScene,
            Down,
            Turn,
            Tilt,
            Nod,
            Rest,
            TestReach,
            AdjustEmittedLight,
            Dim,
            Cool,
            Off,
        ]
    }
    fn perform(&mut self, a: Action) -> Result<crate::embodiment::Reading, &'static str> {
        use Action::*;
        if !self.capabilities().contains(&a) {
            return Err("Unsupported action");
        }
        Ok(match a {
            Presence | OutputState => return Err("No presence sensor"),
            CheckScene => crate::embodiment::Reading::Scene,
            Down => {
                self.pose = a;
                crate::embodiment::Reading::Desk
            }
            TestReach => {
                self.pose = Turn;
                crate::embodiment::Reading::Fixed
            }
            Off => {
                self.level = 0;
                crate::embodiment::Reading::Off
            }
            AdjustEmittedLight | Dim | Cool => {
                self.level = if a == Dim { 26 } else { 86 };
                self.cool = a == Cool;
                crate::embodiment::Reading::Illuminated
            }
            _ => {
                self.pose = a;
                crate::embodiment::Reading::Joint
            }
        })
    }
}
