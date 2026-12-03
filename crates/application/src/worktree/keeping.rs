#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keeping {
    Changes,
    Stash,
    Commits(u32),
    Locked,
    Submodules,
}
