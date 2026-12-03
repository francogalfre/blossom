#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemMarker {
    Bullet,
    Ordered(u32),
    Task { is_done: bool },
}
