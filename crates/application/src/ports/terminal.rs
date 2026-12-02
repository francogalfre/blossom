use crate::jump::JumpPlan;

pub trait Terminals: Send + Sync {
    fn jump(&self, plan: &JumpPlan);
}
