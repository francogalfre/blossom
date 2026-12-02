use blossom_application::catalog::{CatalogAdapter, CatalogEntry};
use ureq::http::Uri;

use crate::plugin::extension;

const SECURE: &str = "https";
const PLAIN: &str = "http";
const LOCAL_HOSTS: [&str; 2] = ["localhost", "127.0.0.1"];
const INDEX: &str = "index.json";
const SIGNATURE: &str = "index.sig";
const MODULES: &str = "modules";
const ADAPTERS: &str = "adapters";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CatalogAddress {
    base: String,
    pub(super) is_local: bool,
}

impl CatalogAddress {
    pub(super) fn parsed(text: &str) -> Option<Self> {
        let uri: Uri = text.parse().ok()?;
        let scheme = uri.scheme_str()?;
        let authority = uri.authority()?;
        let is_local = scheme == PLAIN && LOCAL_HOSTS.contains(&authority.host());
        let is_allowed = scheme == SECURE || is_local;
        if !is_allowed || authority.as_str().contains('@') || uri.query().is_some() {
            return None;
        }
        let path = uri.path().trim_end_matches('/');
        Some(Self {
            base: format!("{scheme}://{authority}{path}/"),
            is_local,
        })
    }

    pub(super) fn index(&self) -> String {
        format!("{}{INDEX}", self.base)
    }

    pub(super) fn signature(&self) -> String {
        format!("{}{SIGNATURE}", self.base)
    }

    pub(super) fn module(&self, entry: &CatalogEntry) -> String {
        format!(
            "{}{MODULES}/{}/{}.{}",
            self.base,
            entry.identifier.0,
            entry.version,
            extension(entry.kind)
        )
    }

    pub(super) fn package_file(&self, adapter: &CatalogAdapter, path: &str) -> String {
        format!(
            "{}{ADAPTERS}/{}/{}/{path}",
            self.base, adapter.identifier.0, adapter.version
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_https_or_plain_http_to_the_machine_itself() {
        for (text, base, is_local) in [
            (
                "https://catalog.example.com",
                "https://catalog.example.com/",
                false,
            ),
            (
                "https://catalog.example.com/plugins/",
                "https://catalog.example.com/plugins/",
                false,
            ),
            ("http://127.0.0.1:8080/", "http://127.0.0.1:8080/", true),
            (
                "http://localhost:9/catalog",
                "http://localhost:9/catalog/",
                true,
            ),
            (
                "https://owner.github.io/blossom",
                "https://owner.github.io/blossom/",
                false,
            ),
        ] {
            let address = CatalogAddress::parsed(text).unwrap();
            assert_eq!(address.index(), format!("{base}index.json"), "{text}");
            assert_eq!(address.signature(), format!("{base}index.sig"), "{text}");
            assert_eq!(address.is_local, is_local, "{text}");
        }
    }

    #[test]
    fn an_address_that_could_reach_elsewhere_or_carry_something_is_refused() {
        for text in [
            "http://catalog.example.com/",
            "ftp://catalog.example.com/",
            "https://user:secret@catalog.example.com/",
            "https://catalog.example.com/?who=me",
            "http://127.0.0.1.example.com/",
            "catalog.example.com",
            "",
            "https://",
        ] {
            assert_eq!(CatalogAddress::parsed(text), None, "{text:?}");
        }
    }
}
