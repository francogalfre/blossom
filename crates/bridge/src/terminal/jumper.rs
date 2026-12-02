use super::SessionTerminal;

#[uniffi::export(with_foreign)]
pub trait TerminalJumper: Send + Sync {
    fn jump(&self, terminal: SessionTerminal);
}
