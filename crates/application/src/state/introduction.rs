#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntroductionStep {
    Welcome,
    Agents,
    Keyboard,
}

impl IntroductionStep {
    pub const ALL: [Self; 3] = [Self::Welcome, Self::Agents, Self::Keyboard];

    pub fn position(self) -> usize {
        Self::ALL.iter().take_while(|&&step| step != self).count() + 1
    }

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self.position()).copied()
    }
}
