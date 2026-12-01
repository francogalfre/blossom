#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Project,
    Missing,
    Broken,
    Binary,
    Full,
    Oversized,
    Strange,
    AtLimits,
    Crowded,
    Sprawling,
    Escaping,
    Swapped,
}
