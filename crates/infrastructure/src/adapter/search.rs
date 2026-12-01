use std::env;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

const PATH_OF_THE_SYSTEM: &str = "/usr/bin:/bin";
const FOLDERS_OF_THE_USER: [&str; 2] = [".bun/bin", ".local/bin"];
const FOLDERS_OF_THE_MACHINE: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];

pub(super) struct SearchPath(OsString);

impl Default for SearchPath {
    fn default() -> Self {
        Self::new(env::var_os("PATH"), env::var_os("HOME").map(PathBuf::from))
    }
}

impl SearchPath {
    pub(super) fn new(inherited: Option<OsString>, home: Option<PathBuf>) -> Self {
        let inherited = inherited.unwrap_or_else(|| OsString::from(PATH_OF_THE_SYSTEM));
        let mut folders: Vec<PathBuf> = env::split_paths(&inherited).collect();

        let of_the_user = home
            .iter()
            .filter(|home| home.is_absolute())
            .flat_map(|home| FOLDERS_OF_THE_USER.map(|folder| home.join(folder)));
        for folder in of_the_user.chain(FOLDERS_OF_THE_MACHINE.map(PathBuf::from)) {
            let can_be_listed = env::join_paths([&folder]).is_ok();
            if can_be_listed && !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        Self(env::join_paths(folders).unwrap_or(inherited))
    }

    pub(super) fn as_os_str(&self) -> &OsStr {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inherited_folders_come_first_and_the_known_ones_follow() {
        assert_eq!(
            search_path(Some("/usr/bin:/bin"), Some("/Users/you")),
            "/usr/bin:/bin:/Users/you/.bun/bin:/Users/you/.local/bin:/opt/homebrew/bin:/usr/local/bin"
        );
    }

    #[test]
    fn a_known_folder_the_path_already_has_keeps_its_place() {
        assert_eq!(
            search_path(Some("/usr/local/bin:/usr/bin"), Some("/Users/you")),
            "/usr/local/bin:/usr/bin:/Users/you/.bun/bin:/Users/you/.local/bin:/opt/homebrew/bin"
        );
    }

    #[test]
    fn what_the_inherited_path_says_is_kept_as_it_is() {
        assert_eq!(
            search_path(Some("bin::/usr/bin"), None),
            "bin::/usr/bin:/opt/homebrew/bin:/usr/local/bin"
        );
    }

    #[test]
    fn without_a_path_the_folders_of_the_system_stand_in_for_it() {
        assert_eq!(
            search_path(None, None),
            "/usr/bin:/bin:/opt/homebrew/bin:/usr/local/bin"
        );
    }

    #[test]
    fn a_home_that_is_not_an_absolute_folder_adds_nothing() {
        for home in ["", "relative"] {
            assert_eq!(
                search_path(Some("/usr/bin"), Some(home)),
                "/usr/bin:/opt/homebrew/bin:/usr/local/bin"
            );
        }
    }

    #[test]
    fn a_home_that_cannot_be_listed_is_left_out() {
        assert_eq!(
            search_path(Some("/usr/bin"), Some("/Users/you:me")),
            "/usr/bin:/opt/homebrew/bin:/usr/local/bin"
        );
    }

    fn search_path(inherited: Option<&str>, home: Option<&str>) -> OsString {
        SearchPath::new(inherited.map(OsString::from), home.map(PathBuf::from))
            .as_os_str()
            .to_owned()
    }
}
