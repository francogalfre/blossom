use blossom_domain::session::SessionIdentifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelForm {
    Peek,
    Request,
    Detail(SessionIdentifier),
    Menu,
}
