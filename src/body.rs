use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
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

pub trait Embodiment {
    fn capabilities(&self) -> &[Action];
    fn perform(&mut self, a: Action) -> Result<(&'static str, &'static str), &'static str>;
}
// Authoritative scene model. The browser renders the same state used by headless tests.
impl Embodiment for Body {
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
    fn perform(&mut self, a: Action) -> Result<(&'static str, &'static str), &'static str> {
        use Action::*;
        if !self.capabilities().contains(&a) {
            return Err("Unsupported action");
        }
        Ok(match a {
            CheckScene => ("scene", "Environment reports a browser-rendered scene."),
            Down => {
                self.pose = a;
                ("desk", "Head lowers toward a flat writing surface.")
            }
            TestReach => {
                self.pose = Turn;
                ("fixed", "Arm turns. Base remains fixed to the desk.")
            }
            Off => {
                self.level = 0;
                ("off", "Output is off.")
            }
            AdjustEmittedLight | Dim | Cool => {
                self.level = if a == Dim { 26 } else { 86 };
                self.cool = a == Cool;
                ("light", "Emitted light illuminates the writing surface.")
            }
            _ => {
                self.pose = a;
                ("joint", "Head pivots at the joint.")
            }
        })
    }
}
