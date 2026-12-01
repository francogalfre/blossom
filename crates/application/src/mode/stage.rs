use blossom_domain::session::Session;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentStage {
    pub name: String,
    pub position: usize,
    pub count: usize,
}

impl CurrentStage {
    pub fn of(session: &Session) -> Option<Self> {
        let (index, stage) = session.current_stage()?;

        Some(Self {
            name: stage.name.clone(),
            position: index + 1,
            count: session.stages.len(),
        })
    }
}
