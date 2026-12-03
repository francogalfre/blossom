use super::Folder;

pub(crate) const MOST_PROMPT_BYTES: usize = 64 * 1024;
pub(crate) const MOST_QUEUED_PROMPTS: usize = 8;
pub(crate) const MOST_OWNED_SESSIONS: usize = 4;
pub(crate) const MOST_FOLDER_BYTES: usize = 1024;
pub(crate) const MOST_REMEMBERED_FOLDERS: usize = 8;

pub fn remembered(folders: Vec<Folder>) -> Vec<Folder> {
    folders.into_iter().take(MOST_REMEMBERED_FOLDERS).collect()
}
