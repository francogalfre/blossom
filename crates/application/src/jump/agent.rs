use blossom_domain::session::Terminal;

use super::application::{ORCA, T3_CODE, TerminalApplication};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentApplication {
    T3Code,
    Orca,
}

impl AgentApplication {
    pub(super) fn of(terminal: &Terminal) -> Option<Self> {
        let bundle_identifier = TerminalApplication::of(terminal).bundle_identifier()?;
        [Self::T3Code, Self::Orca]
            .into_iter()
            .find(|application| application.bundle_identifier() == bundle_identifier)
    }

    fn bundle_identifier(self) -> &'static str {
        match self {
            Self::T3Code => T3_CODE,
            Self::Orca => ORCA,
        }
    }
}
