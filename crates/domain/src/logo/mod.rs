mod grammar;

const MAXIMUM_NAME_LENGTH: usize = 32;
const MAXIMUM_PATH_LENGTH: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Logo {
    Catalog(String),
    Path(String),
}

impl Logo {
    pub fn from_catalog(name: &str) -> Option<Self> {
        let is_one_word = !name.is_empty()
            && name.len() <= MAXIMUM_NAME_LENGTH
            && name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
        is_one_word.then(|| Self::Catalog(name.to_owned()))
    }

    pub fn from_path(data: &str) -> Option<Self> {
        let is_a_shape = data.len() <= MAXIMUM_PATH_LENGTH && grammar::is_path_data(data);
        is_a_shape.then(|| Self::Path(data.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_of_one_lowercase_word_is_a_catalog_logo() {
        assert_eq!(
            Logo::from_catalog("claude"),
            Some(Logo::Catalog("claude".to_owned()))
        );
        assert_eq!(
            Logo::from_catalog("v0"),
            Some(Logo::Catalog("v0".to_owned()))
        );
    }

    #[test]
    fn a_name_that_is_not_one_lowercase_word_is_no_logo() {
        for name in ["", "Claude", "git hub", "../claude", "a-b", &"a".repeat(33)] {
            assert_eq!(Logo::from_catalog(name), None, "{name:?}");
        }
    }

    #[test]
    fn path_data_is_a_logo() {
        for data in [
            "M0 0L24 24",
            "m1 2 3 4z",
            "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4a6 6 0 1 1 0 12",
            "M8.144 19.182a1.445 1.445 0 00-1.237-.868l-1.615-4.976",
            "M1e1-2.5E-1.5.5h3v-3t1 1q1 1 2 2s1 1 2 2c1 1 2 2 3 3Z",
            " M 0,0 \n L 1,1 ",
            "M0,0 1 , 1,2,2",
            "M0 0a1 1 0 0,1,1,1",
            "M0 0zM1 1z",
        ] {
            assert_eq!(Logo::from_path(data), Some(Logo::Path(data.to_owned())));
        }
    }

    #[test]
    fn text_that_is_not_path_data_is_no_logo() {
        for data in [
            "",
            " ",
            "L0 0",
            "0 0",
            "M0",
            "M0 0 1",
            "M0 0L",
            "M0 0z1 1",
            "M0 0a1 1 0 2 0 1 1",
            "M0 0a1 1 0 0 1",
            "M0 0 url(#shape)",
            "M0 0<script>",
            "M0 0L1e 0",
            "M0 0L- 0",
            "M0 0L. 0",
            "M0 0L1 1\u{e9}",
            ",M0 0",
            "M,0,0",
            "M0,,0",
            "M0 0,",
            "M0 0z,",
            "M0 0,L1 1",
            "M0 0a1 1 0 0,,1 1 1",
            "<svg><path d=\"M0 0\"/></svg>",
        ] {
            assert_eq!(Logo::from_path(data), None, "{data:?}");
        }
    }

    #[test]
    fn a_number_too_large_to_draw_is_no_logo() {
        assert_eq!(Logo::from_path("M0 0L1e999 0"), None);
        assert_eq!(Logo::from_path("M0 0L1000001 0"), None);
        assert!(Logo::from_path("M0 0L1000000 0").is_some());
    }

    #[test]
    fn path_data_past_the_longest_allowed_is_no_logo() {
        let longest = format!("M0 0{}", "L1 1".repeat((MAXIMUM_PATH_LENGTH - 4) / 4));
        assert_eq!(longest.len(), MAXIMUM_PATH_LENGTH);
        assert!(Logo::from_path(&longest).is_some());
        assert_eq!(Logo::from_path(&format!("{longest} ")), None);
    }
}
