use super::Panel;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelContent {
    Loading,
    Shown(Panel),
    Unavailable,
}
