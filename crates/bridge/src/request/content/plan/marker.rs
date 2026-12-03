use blossom_domain::request;

#[derive(uniffi::Enum)]
pub enum PlanItemMarker {
    Bullet,
    Ordered { number: u32 },
    Task { is_done: bool },
}

impl From<request::ItemMarker> for PlanItemMarker {
    fn from(marker: request::ItemMarker) -> Self {
        match marker {
            request::ItemMarker::Bullet => Self::Bullet,
            request::ItemMarker::Ordered(number) => Self::Ordered { number },
            request::ItemMarker::Task { is_done } => Self::Task { is_done },
        }
    }
}
