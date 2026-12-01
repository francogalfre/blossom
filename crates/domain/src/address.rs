const SCHEME: &str = "https://";
const MAXIMUM_LENGTH: usize = 2048;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebAddress(String);

impl WebAddress {
    pub fn parse(text: &str) -> Option<Self> {
        let host = text.strip_prefix(SCHEME)?;
        let is_a_web_page = text.len() <= MAXIMUM_LENGTH
            && !host.is_empty()
            && !host.starts_with('/')
            && text.bytes().all(|byte| byte.is_ascii_graphic());
        is_a_web_page.then(|| Self(text.to_owned()))
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_of_a_run_is_a_web_address() {
        let page = "https://github.com/galfrevn/blossom/actions/runs/46579417891";

        assert_eq!(
            WebAddress::parse(page).map(|address| address.text().to_owned()),
            Some(page.to_owned())
        );
    }

    #[test]
    fn an_address_that_is_not_a_secure_web_page_is_refused() {
        for text in [
            "",
            "https://",
            "https:///etc/passwd",
            "http://github.com",
            "HTTPS://github.com",
            "file:///Applications/Calculator.app",
            "javascript:alert(1)",
            "vscode://open",
            "github.com/galfrevn/blossom",
            "https://github.com/a b",
            "https://github.com/\nrm",
            "https://github.com/\u{202e}moc.elgoog",
            "https://git\u{200b}hub.com",
            "https://g\u{ed}thub.com",
            " https://github.com",
        ] {
            assert_eq!(WebAddress::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn an_address_past_the_longest_allowed_is_refused() {
        let longest = format!("https://{}", "a".repeat(MAXIMUM_LENGTH - SCHEME.len()));

        assert!(WebAddress::parse(&longest).is_some());
        assert_eq!(WebAddress::parse(&format!("{longest}a")), None);
    }
}
