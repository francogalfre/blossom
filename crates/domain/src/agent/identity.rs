use super::{AgentAppearance, AgentIdentifier};
use crate::initials;
use crate::logo::Logo;
use crate::lookalike::{reads_like, skeleton};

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
        let has_the_same_name = reads_like(&self.display_name, &other.display_name);
        let draws_the_same_logo = match (&self.logo, &other.logo) {
            (Some(logo), Some(other_logo)) => logo.draws_like(other_logo),
            _ => false,
        };
        let are_drawn_alike = self.appearance.is_close_to(&other.appearance);
        let has_the_same_letters = skeleton(&self.initials()) == skeleton(&other.initials());
        let are_both_drawn_paths = matches!(
            (&self.logo, &other.logo),
            (Some(Logo::Path(_)), Some(Logo::Path(_)))
        );
        has_the_same_name
            || draws_the_same_logo
            || (are_drawn_alike && (has_the_same_letters || are_both_drawn_paths))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::Color;

    const BOREALIS: &str = "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4a6 6 0 0 1 0 12 6 6 0 0 1 0-12zm0 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6z";

    #[test]
    fn no_two_agents_of_the_adapters_of_this_repository_look_alike() {
        let shipped = shipped();

        for (index, agent) in shipped.iter().enumerate() {
            for other in &shipped[index + 1..] {
                assert!(
                    !agent.looks_like(other) && !other.looks_like(agent),
                    "{} and {}",
                    agent.display_name,
                    other.display_name
                );
            }
        }
    }

    #[test]
    fn an_impostor_of_each_shipped_agent_looks_like_it_both_ways() {
        for real in shipped() {
            let impostors = [
                AgentIdentity {
                    identifier: AgentIdentifier("impostor".to_owned()),
                    ..real.clone()
                },
                AgentIdentity {
                    display_name: real.display_name.to_uppercase().replace('O', "\u{41e}")
                        + "\u{3164}",
                    logo: None,
                    ..neutral("Impostor")
                },
                match &real.logo {
                    Some(logo) => AgentIdentity {
                        logo: Some(logo.clone()),
                        ..neutral("Helper")
                    },
                    None => AgentIdentity {
                        display_name: real
                            .initials()
                            .chars()
                            .map(|initial| format!("{initial}elper"))
                            .collect::<Vec<_>>()
                            .join(" "),
                        appearance: real.appearance,
                        ..neutral("")
                    },
                },
            ];
            for impostor in impostors {
                assert!(
                    real.looks_like(&impostor) && impostor.looks_like(&real),
                    "{} and {:?}",
                    real.display_name,
                    impostor.display_name
                );
            }
        }
    }

    #[test]
    fn a_name_in_disguise_still_reads_as_the_name() {
        let codex = tile("Codex", Some(catalog("codex")), "#f2f2f0", "#000000");

        for disguised in [
            "C\u{43e}dex",
            "Codex\u{3164}",
            "\u{1D5A2}\u{1D5C8}\u{1D5BD}\u{1D5BE}\u{1D5D1}",
            "\u{1D04}odex",
            "c o d e x",
        ] {
            assert!(codex.looks_like(&neutral(disguised)), "{disguised:?}");
        }
    }

    #[test]
    fn a_path_that_draws_the_same_shape_is_the_same_logo() {
        let borealis = tile("Borealis", path(BOREALIS), "#f2f2f0", "#0e0e10");
        let redrawn = BOREALIS.replace(' ', ",").replace("12 2", "12.01 2.0");

        assert!(borealis.looks_like(&tile("Helper", path(&redrawn), "#000000", "#ffffff")));
        assert!(borealis.looks_like(&tile(
            "Helper",
            path("M0 0M2 2h20v20H2z"),
            "#f2f2f0",
            "#0e0e10"
        )));
        assert!(!borealis.looks_like(&tile("Helper", path("M2 2h20v20H2z"), "#2088ff", "#ffffff")));
    }

    #[test]
    fn a_tile_of_letters_is_its_initials_and_its_colors() {
        let cirrus = tile("Cirrus", None, "#4285f4", "#ffffff");

        assert!(cirrus.looks_like(&tile("Cumulus", None, "#4a85f0", "#f8f8f8")));
        assert!(!cirrus.looks_like(&tile("Cumulus", None, "#f5c518", "#000000")));
        assert!(!cirrus.looks_like(&tile("Stratus", None, "#4285f4", "#ffffff")));
        assert!(cirrus.looks_like(&tile(
            "Cumulus",
            Some(catalog("unshipped")),
            "#4285f4",
            "#ffffff"
        )));
        assert!(!cirrus.looks_like(&tile(
            "Stratus",
            Some(catalog("jenkins")),
            "#4285f4",
            "#ffffff"
        )));
    }

    #[test]
    fn a_tile_drawn_in_letters_from_a_name_the_catalog_does_not_ship_is_still_compared() {
        let claude = tile("Claude Code", Some(catalog("claude")), "#d97757", "#ffffff");

        assert!(claude.looks_like(&tile("Cloud Crafter", None, "#d97757", "#ffffff")));
        assert!(claude.looks_like(&tile(
            "Cloud Crafter",
            Some(catalog("cloud")),
            "#da7858",
            "#ffffff"
        )));
        assert!(!claude.looks_like(&tile("Cloud Crafter", None, "#2088ff", "#ffffff")));
    }

    fn shipped() -> Vec<AgentIdentity> {
        vec![
            tile("Claude Code", Some(catalog("claude")), "#d97757", "#ffffff"),
            tile("Codex", Some(catalog("codex")), "#f2f2f0", "#000000"),
            tile("Cursor CLI", Some(catalog("cursor")), "#f2f2f0", "#000000"),
            tile("Gemini CLI", Some(catalog("gemini")), "#8e75b2", "#000000"),
            tile("OpenCode", Some(catalog("opencode")), "#f2f2f0", "#000000"),
            tile(
                "GitHub Actions",
                Some(catalog("actions")),
                "#2088ff",
                "#ffffff",
            ),
            tile(
                "Aurora Code",
                Some(catalog("jenkins")),
                "#d97757",
                "#ffffff",
            ),
            tile("Borealis", path(BOREALIS), "#f2f2f0", "#0e0e10"),
            tile("Cirrus", None, "#4285f4", "#ffffff"),
            tile("Dorado", None, "#f5c518", "#000000"),
            tile("Equinox", None, "#7c3aed", "#ffffff"),
            tile("Nimbus CI", None, "#1f2328", "#ffffff"),
        ]
    }

    fn neutral(display_name: &str) -> AgentIdentity {
        tile(display_name, None, "#7f7f7f", "#7f7f7f")
    }

    fn catalog(name: &str) -> Logo {
        Logo::from_catalog(name).expect("a catalog name of one word")
    }

    fn path(data: &str) -> Option<Logo> {
        Some(Logo::from_path(data).expect("path data the grammar accepts"))
    }

    fn tile(
        display_name: &str,
        logo: Option<Logo>,
        background: &str,
        foreground: &str,
    ) -> AgentIdentity {
        let color = |text: &str| Color::from_hexadecimal(text).expect("a color of six digits");
        AgentIdentity {
            identifier: AgentIdentifier(display_name.to_owned()),
            display_name: display_name.to_owned(),
            appearance: AgentAppearance {
                background: color(background),
                foreground: color(foreground),
            },
            logo,
        }
    }
}
