#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateRefusal {
    DevelopmentBuild,
    NoKey,
    Translocated,
    ReadOnlyVolume,
    UnwritableFolder,
}
