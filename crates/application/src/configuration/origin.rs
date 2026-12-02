use crate::connection::IncludedAdapter;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AdapterOrigin {
    #[default]
    Own,
    Included(IncludedAdapter),
}
