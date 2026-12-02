use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl PackageVersion {
    pub fn parsed(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(number);
        let version = Self {
            major: parts.next()??,
            minor: parts.next()??,
            patch: parts.next()??,
        };
        match parts.next() {
            None => Some(version),
            Some(_) => None,
        }
    }
}

impl fmt::Display for PackageVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn number(part: &str) -> Option<u64> {
    let is_written_plainly = !part.is_empty()
        && part.bytes().all(|byte| byte.is_ascii_digit())
        && (part == "0" || !part.starts_with('0'));
    is_written_plainly.then(|| part.parse().ok()).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_three_whole_numbers_compared_as_numbers() {
        let older = PackageVersion::parsed("0.9.0").unwrap();
        let newer = PackageVersion::parsed("0.10.0").unwrap();

        assert!(older < newer);
        assert_eq!(newer.to_string(), "0.10.0");
    }

    #[test]
    fn anything_else_is_no_version() {
        for text in [
            "",
            "1",
            "1.0",
            "1.0.0.0",
            "01.0.0",
            "1.0.x",
            "-1.0.0",
            "1..0",
            " 1.0.0",
            "1.0.0+1",
            "99999999999999999999.0.0",
        ] {
            assert_eq!(PackageVersion::parsed(text), None, "{text:?}");
        }
    }
}
