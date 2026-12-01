use blossom_domain::session::{Session, Stage};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentStage {
    pub name: String,
    pub position: usize,
    pub count: usize,
}

impl CurrentStage {
    pub fn of(session: &Session) -> Option<Self> {
        session
            .current_stage()
            .map(|(index, stage)| Self::at(session, index, stage))
    }

    pub fn stopped(session: &Session) -> Option<Self> {
        session
            .failed_stage()
            .map(|(index, stage)| Self::at(session, index, stage))
    }

    fn at(session: &Session, index: usize, stage: &Stage) -> Self {
        Self {
            name: stage.name.clone(),
            position: index + 1,
            count: session.stages.len(),
        }
    }
}
