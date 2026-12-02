use std::fs;
use std::path::Path;

pub(super) fn usable(folder: &Path, home: Option<&Path>) -> Option<String> {
    let resolved = fs::canonicalize(folder).ok()?;
    let is_home = home
        .and_then(|home| fs::canonicalize(home).ok())
        .is_some_and(|home| home == resolved);
    let is_below_the_root = resolved.parent().is_some();
    (resolved.is_dir() && is_below_the_root && !is_home)
        .then(|| resolved.to_str().map(str::to_owned))
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::temporary::TemporaryFolder;

    #[test]
    fn a_folder_is_usable_when_it_exists_and_is_neither_the_root_nor_the_home_folder() {
        let home = TemporaryFolder::new("home");
        let project = home.0.join("project");
        fs::create_dir_all(&project).unwrap();
        fs::write(home.0.join("file"), "").unwrap();
        let usable_in_home = |folder: &Path| usable(folder, Some(&home.0));

        assert_eq!(
            usable_in_home(&home.0.join("project/../project")),
            fs::canonicalize(&project)
                .ok()
                .and_then(|path| path.to_str().map(str::to_owned))
        );
        assert_eq!(usable_in_home(&home.0), None);
        assert_eq!(usable_in_home(&home.0.join("project/..")), None);
        assert_eq!(usable_in_home(&home.0.join("file")), None);
        assert_eq!(usable_in_home(&home.0.join("absent")), None);
        assert_eq!(usable_in_home(Path::new("/")), None);
    }
}
