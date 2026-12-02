use blossom_plugin::{Block, Button, Command};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Today,
    Week,
    Month,
}

impl Period {
    const ALL: [Self; 3] = [Self::Today, Self::Week, Self::Month];

    pub fn named(command_identifier: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|period| period.command_identifier() == command_identifier)
    }

    pub fn commands() -> Vec<Command> {
        Self::ALL
            .into_iter()
            .map(|period| Command {
                command_identifier: period.command_identifier().to_owned(),
                title: period.title().to_owned(),
            })
            .collect()
    }

    pub(crate) fn others(self) -> Block {
        Block::Buttons {
            buttons: Self::ALL
                .into_iter()
                .filter(|period| *period != self)
                .map(|period| Button {
                    label: period.title().to_owned(),
                    command_identifier: period.command_identifier().to_owned(),
                })
                .collect(),
        }
    }

    pub(crate) fn days_before_today(self, day_of_the_month: i64) -> i64 {
        match self {
            Self::Today => 0,
            Self::Week => 6,
            Self::Month => day_of_the_month - 1,
        }
    }

    fn command_identifier(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Week => "Last 7 days",
            Self::Month => "This month",
        }
    }
}
