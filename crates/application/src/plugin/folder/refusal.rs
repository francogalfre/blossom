#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderRefusal {
    WholeHome,
    OutsideHome,
    NotAFolder,
}
