#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Installation {
    Looking,
    Found,
    Missing,
}
