mod drawing;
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

    pub fn draws_like(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Catalog(name), Self::Catalog(other_name)) => name == other_name,
            (Self::Path(data), Self::Path(other_data)) => {
                drawing::drawing(data) == drawing::drawing(other_data)
            }
            (Self::Catalog(_), Self::Path(_)) | (Self::Path(_), Self::Catalog(_)) => false,
        }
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
        for data in include_str!("accepted.txt").lines() {
            assert_eq!(Logo::from_path(data), Some(Logo::Path(data.to_owned())));
        }
    }

    #[test]
    fn path_data_may_break_its_lines_anywhere_white_space_may_be() {
        let data = " M 0,0 \n L 9,9\t0 9 \r\n z \u{c}";

        assert_eq!(Logo::from_path(data), Some(Logo::Path(data.to_owned())));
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
        assert_eq!(Logo::from_path("M0 0L1e999 0 0 5z"), None);
        assert_eq!(Logo::from_path("M0 0L1000001 0 0 5z"), None);
        assert!(Logo::from_path("M0 0L1000000 0 0 5z").is_some());
    }

    #[test]
    fn a_radius_too_small_to_draw_is_no_logo() {
        for data in [
            "M0 0a1e-300 1e-300 0 0 1 5 5v5z",
            "M0 0a1e6 1e-140 45 1 1 20 20z",
            "M0 0a0.0000009 1 0 0 1 5 5z",
            "M0 0a1 -1e-7 0 0 1 5 5z",
        ] {
            assert_eq!(Logo::from_path(data), None, "{data:?}");
        }
        assert!(Logo::from_path("M0 0a0.000001 1 0 0 1 5 5z").is_some());
        assert!(Logo::from_path("M0 0a0 0e0 0 0 1 5 5z").is_some());
    }

    #[test]
    fn a_number_that_is_only_the_noise_of_arithmetic_is_kept() {
        assert!(Logo::from_path("M0 0L1.7763568e-15 5 5 5z").is_some());
        assert!(Logo::from_path("M0 0a1 1 0 0 1 1e-200 0h5v5z").is_some());
    }

    #[test]
    fn path_data_past_the_longest_allowed_is_no_logo() {
        let longest = format!("M0 0{}", "L1 1".repeat((MAXIMUM_PATH_LENGTH - 4) / 4));
        assert_eq!(longest.len(), MAXIMUM_PATH_LENGTH);
        assert!(Logo::from_path(&longest).is_some());
        assert_eq!(Logo::from_path(&format!("{longest} ")), None);
    }
}
