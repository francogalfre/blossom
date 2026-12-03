use super::JumpPlan;

#[uniffi::export(with_foreign)]
pub trait TerminalJumper: Send + Sync {
    fn jump(&self, plan: JumpPlan);
}
