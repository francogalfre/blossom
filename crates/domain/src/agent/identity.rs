use super::{AgentAppearance, AgentIdentifier};
use crate::initials;
use crate::logo::Logo;
use crate::lookalike::skeleton;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentIdentity {
    pub identifier: AgentIdentifier,
    pub display_name: String,
    pub appearance: AgentAppearance,
    pub logo: Option<Logo>,
}

impl AgentIdentity {
    pub fn initials(&self) -> String {
        initials::of(&self.display_name)
    }

    pub fn looks_like(&self, other: &Self) -> bool {
        let has_the_same_logo = self.logo.is_some() && self.logo == other.logo;
        skeleton(&self.display_name) == skeleton(&other.display_name)
            || has_the_same_logo
            || self.appearance.is_close_to(&other.appearance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::Color;

    #[test]
    fn an_agent_looks_like_another_with_its_name_its_logo_or_its_colors() {
        let codex = agent("Codex", Some("codex"), 0xf2);

        assert!(codex.looks_like(&agent("CODEX", None, 0)));
        assert!(codex.looks_like(&agent("C\u{43e}dex", None, 0)));
        assert!(codex.looks_like(&agent("Helper", Some("codex"), 0)));
        assert!(codex.looks_like(&agent("Helper", None, 0xf2)));
    }

    #[test]
    fn agents_with_a_name_a_logo_and_colors_of_their_own_do_not_look_alike() {
        let codex = agent("Codex", Some("codex"), 0xf2);

        assert!(!codex.looks_like(&agent("Claude Code", Some("claude"), 0x60)));
        assert!(!agent("Aurora", None, 0).looks_like(&agent("Borealis", None, 0x80)));
    }

    fn agent(display_name: &str, logo: Option<&str>, red: u8) -> AgentIdentity {
        AgentIdentity {
            identifier: AgentIdentifier(display_name.to_owned()),
            display_name: display_name.to_owned(),
            appearance: AgentAppearance {
                background: Color {
                    red,
                    green: 0,
                    blue: 0,
                },
                foreground: Color {
                    red: 255,
                    green: 255,
                    blue: 255,
                },
            },
            logo: logo.and_then(Logo::from_catalog),
        }
    }
}
