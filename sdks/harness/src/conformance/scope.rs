pub(super) fn within(path: &str, folder: &str) -> bool {
    let path = path.trim_end_matches('/');
    let folder = folder.trim_end_matches('/');
    path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

pub(super) fn related(path: &str, other: &str) -> bool {
    within(path, other) || within(other, path)
}

pub(super) fn looks_like_a_file(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(|name| {
        name.starts_with('.') || name.get(1..).is_some_and(|rest| rest.contains('.'))
    })
}
