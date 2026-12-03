mod jumper;
mod plan;

use std::sync::Arc;

use blossom_application::jump;
use blossom_application::ports::Terminals;
pub use jumper::TerminalJumper;
pub use plan::JumpPlan;

pub struct ForeignTerminals(pub Arc<dyn TerminalJumper>);

impl Terminals for ForeignTerminals {
    fn jump(&self, plan: &jump::JumpPlan) {
        self.0.jump(JumpPlan::from(plan.clone()));
    }
}
