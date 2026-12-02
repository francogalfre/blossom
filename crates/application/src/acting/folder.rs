use super::limits::MOST_FOLDER_BYTES;

const SEPARATOR: char = '/';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder(String);

impl Folder {
    pub fn chosen(path: &str) -> Option<Self> {
        let is_absolute = path.starts_with(SEPARATOR);
        let mut names = path.split(SEPARATOR).filter(|name| !name.is_empty());
        let is_plain = names.clone().all(|name| name != "." && name != "..");
        let is_below_the_root = names.next().is_some();
        let is_readable = path.len() <= MOST_FOLDER_BYTES && !path.chars().any(char::is_control);
        (is_absolute && is_plain && is_below_the_root && is_readable).then(|| Self(path.to_owned()))
    }

    pub fn path(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_an_absolute_plain_path_below_the_root() {
        assert!(Folder::chosen("/Users/you/blossom").is_some());
        assert!(Folder::chosen("/Users/you/blossom/").is_some());

        for refused in [
            "",
            "/",
            "//",
            "blossom",
            "./blossom",
            "~/blossom",
            "/Users/you/../other",
            "/Users/you/./blossom",
            "/Users/you/line\nbreak",
        ] {
            assert_eq!(Folder::chosen(refused), None, "{refused:?}");
        }
        assert_eq!(
            Folder::chosen(&format!("/{}", "a".repeat(MOST_FOLDER_BYTES))),
            None
        );
    }
}
