use blossom_application::connection;

#[derive(uniffi::Enum, Clone, Copy)]
pub enum IncludedAdapter {
    Claude,
    Codex,
    Gemini,
    Cursor,
    OpenCode,
    Actions,
}

impl From<connection::IncludedAdapter> for IncludedAdapter {
    fn from(adapter: connection::IncludedAdapter) -> Self {
        match adapter {
            connection::IncludedAdapter::Claude => Self::Claude,
            connection::IncludedAdapter::Codex => Self::Codex,
            connection::IncludedAdapter::Gemini => Self::Gemini,
            connection::IncludedAdapter::Cursor => Self::Cursor,
            connection::IncludedAdapter::OpenCode => Self::OpenCode,
            connection::IncludedAdapter::Actions => Self::Actions,
        }
    }
}

impl From<IncludedAdapter> for connection::IncludedAdapter {
    fn from(adapter: IncludedAdapter) -> Self {
        match adapter {
            IncludedAdapter::Claude => Self::Claude,
            IncludedAdapter::Codex => Self::Codex,
            IncludedAdapter::Gemini => Self::Gemini,
            IncludedAdapter::Cursor => Self::Cursor,
            IncludedAdapter::OpenCode => Self::OpenCode,
            IncludedAdapter::Actions => Self::Actions,
        }
    }
}
