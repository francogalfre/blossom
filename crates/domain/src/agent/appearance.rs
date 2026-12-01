use super::Color;

const CLOSEST_TOLD_APART: u8 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentAppearance {
    pub background: Color,
    pub foreground: Color,
}

impl AgentAppearance {
    pub fn is_close_to(&self, other: &Self) -> bool {
        let is_near = |first: Color, second: Color| {
            [
                (first.red, second.red),
                (first.green, second.green),
                (first.blue, second.blue),
            ]
            .into_iter()
            .all(|(one, another)| one.abs_diff(another) < CLOSEST_TOLD_APART)
        };
        is_near(self.background, other.background) && is_near(self.foreground, other.foreground)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_within_a_few_steps_of_each_channel_look_the_same() {
        let codex = appearance(0xf2, 0x00);

        assert!(codex.is_close_to(&appearance(0xf1, 0x0e)));
        assert!(!codex.is_close_to(&appearance(0xd2, 0x00)));
        assert!(!codex.is_close_to(&appearance(0xf2, 0x40)));
    }

    fn appearance(background: u8, foreground: u8) -> AgentAppearance {
        AgentAppearance {
            background: Color {
                red: background,
                green: background,
                blue: background,
            },
            foreground: Color {
                red: foreground,
                green: foreground,
                blue: foreground,
            },
        }
    }
}
