use crate::acting::Folder;
use crate::fresh::NewSessionForm;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedFolder {
    pub path: String,
    pub name: String,
    pub session_count: usize,
    pub is_chosen: bool,
    pub is_remembered: bool,
}

impl OfferedFolder {
    pub fn project(state: &NotchState, folder: &Folder, form: &NewSessionForm) -> Self {
        let path = folder.path();
        Self {
            path: path.to_owned(),
            name: path
                .split('/')
                .rfind(|name| !name.is_empty())
                .unwrap_or(path)
                .to_owned(),
            session_count: state
                .acting
                .owned
                .iter()
                .filter(|(session_identifier, owned)| {
                    *owned == folder && state.session(session_identifier).is_some()
                })
                .count(),
            is_chosen: form.folder.as_ref() == Some(folder),
            is_remembered: state.acting.folders.contains(folder),
        }
    }
}
