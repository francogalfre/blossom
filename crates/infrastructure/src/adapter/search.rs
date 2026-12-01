use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const FOLDERS_OF_THE_USER: [&str; 2] = [".bun/bin", ".local/bin"];
const FOLDERS_OF_THE_SYSTEM: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];

pub(super) struct SearchPath {
    folders: Vec<PathBuf>,
}

impl Default for SearchPath {
    fn default() -> Self {
        Self::new(env::var_os("PATH"), env::var_os("HOME").map(PathBuf::from))
    }
}

impl SearchPath {
    pub(super) fn new(inherited: Option<OsString>, home: Option<PathBuf>) -> Self {
        let of_the_user = home
            .iter()
            .flat_map(|home| FOLDERS_OF_THE_USER.map(|folder| home.join(folder)));
        let known = of_the_user.chain(FOLDERS_OF_THE_SYSTEM.map(PathBuf::from));

        let mut folders: Vec<PathBuf> = inherited.iter().flat_map(env::split_paths).collect();
        for folder in known {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        Self { folders }
    }

    pub(super) fn resolve(&self, program: &str, working_directory: &Path) -> Option<PathBuf> {
        if program.contains('/') {
            let path = working_directory.join(program);
            return path.is_file().then_some(path);
        }
        self.folders
            .iter()
            .map(|folder| folder.join(program))
            .find(|candidate| candidate.is_file())
    }

    pub(super) fn joined(&self) -> Option<OsString> {
        env::join_paths(&self.folders).ok()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    struct TemporaryFolder(PathBuf);

    impl TemporaryFolder {
        fn new(name: &str) -> Self {
            let folder =
                env::temp_dir().join(format!("blossom-search-{}-{name}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn holding(&self, file: &str) -> PathBuf {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "").unwrap();
            path
        }
    }

    impl Drop for TemporaryFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_inherited_folders_come_first_and_the_known_ones_follow() {
        let search = SearchPath::new(
            Some(OsString::from("/usr/bin:/bin")),
            Some(PathBuf::from("/Users/you")),
        );

        assert_eq!(
            search.joined(),
            Some(OsString::from(
                "/usr/bin:/bin:/Users/you/.bun/bin:/Users/you/.local/bin:/opt/homebrew/bin:/usr/local/bin"
            ))
        );
    }

    #[test]
    fn a_known_folder_the_path_already_has_keeps_its_place() {
        let search = SearchPath::new(
            Some(OsString::from("/usr/local/bin:/usr/bin")),
            Some(PathBuf::from("/Users/you")),
        );

        assert_eq!(
            search.joined(),
            Some(OsString::from(
                "/usr/local/bin:/usr/bin:/Users/you/.bun/bin:/Users/you/.local/bin:/opt/homebrew/bin"
            ))
        );
    }

    #[test]
    fn without_a_path_and_a_home_only_the_folders_of_the_system_are_left() {
        let search = SearchPath::new(None, None);

        assert_eq!(
            search.joined(),
            Some(OsString::from("/opt/homebrew/bin:/usr/local/bin"))
        );
    }

    #[test]
    fn a_command_is_found_in_a_folder_of_the_user_that_the_path_lacks() {
        let home = TemporaryFolder::new("home");
        let installed = home.holding(".bun/bin/bun");
        let search = SearchPath::new(Some(OsString::from("/usr/bin:/bin")), Some(home.0.clone()));

        assert_eq!(search.resolve("bun", Path::new("/")), Some(installed));
        assert_eq!(search.resolve("absent", Path::new("/")), None);
        assert_eq!(search.resolve("", Path::new("/")), None);
    }

    #[test]
    fn the_first_folder_that_has_the_command_wins() {
        let inherited = TemporaryFolder::new("inherited");
        let home = TemporaryFolder::new("later");
        let first = inherited.holding("bun");
        home.holding(".bun/bin/bun");
        let search = SearchPath::new(
            Some(inherited.0.clone().into_os_string()),
            Some(home.0.clone()),
        );

        assert_eq!(search.resolve("bun", Path::new("/")), Some(first));
    }

    #[test]
    fn a_command_with_a_slash_is_a_path_from_the_working_directory() {
        let folder = TemporaryFolder::new("relative");
        let script = folder.holding("scripts/adapter");
        let search = SearchPath::new(Some(folder.0.join("scripts").into_os_string()), None);

        assert_eq!(
            search.resolve("scripts/adapter", &folder.0),
            Some(script.clone())
        );
        assert_eq!(
            search.resolve(script.to_str().unwrap(), Path::new("/elsewhere")),
            Some(script)
        );
        assert_eq!(search.resolve("./adapter", &folder.0), None);
    }
}
