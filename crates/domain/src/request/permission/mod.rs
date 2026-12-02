mod option;

pub use option::{PermissionOption, PermissionOptionKind};

use super::option::can_be_offered;
use super::{Description, OptionIdentifier, RequestContent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRequest {
    pub description: Description,
    pub options: Vec<PermissionOption>,
    pub content: Option<RequestContent>,
}

impl PermissionRequest {
    pub fn new(description: Description, options: Vec<PermissionOption>) -> Option<Self> {
        let named: Vec<_> = options
            .iter()
            .map(|option| (&option.identifier, option.name.as_str()))
            .collect();
        let has_one_option_of_each_kind = options.iter().enumerate().all(|(position, option)| {
            options[..position]
                .iter()
                .all(|earlier| earlier.kind != option.kind)
        });
        (can_be_offered(&named) && has_one_option_of_each_kind).then_some(Self {
            description,
            options,
            content: None,
        })
    }

    pub fn with_content(self, content: Option<RequestContent>) -> Self {
        Self { content, ..self }
    }

    pub fn option(&self, option_identifier: &OptionIdentifier) -> Option<&PermissionOption> {
        self.options
            .iter()
            .find(|option| &option.identifier == option_identifier)
    }

    pub fn can_be_chosen(&self, option: &PermissionOption) -> bool {
        !(self.description.is_cut() && option.kind.is_approval())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_permission_offers_one_to_four_options() {
        for count in 1..=4 {
            assert!(
                permission_with(numbered(count)).is_some(),
                "{count} options"
            );
        }
        assert_eq!(permission_with(Vec::new()), None);
        assert_eq!(permission_with(numbered(5)), None);
    }

    #[test]
    fn an_option_identifier_is_one_to_one_hundred_and_twenty_eight_characters() {
        assert!(permission_with(vec![option(&"é".repeat(128), "Allow")]).is_some());
        assert_eq!(
            permission_with(vec![option(&"é".repeat(129), "Allow")]),
            None
        );
        assert_eq!(permission_with(vec![option("", "Allow")]), None);
    }

    #[test]
    fn two_options_that_share_an_identifier_or_draw_the_same_name_are_refused() {
        assert_eq!(
            permission_with(vec![option("allow", "Allow"), rejecting("allow", "Reject")]),
            None
        );
        assert_eq!(
            permission_with(vec![
                option("allow", "Allow"),
                rejecting("other", "Al\u{200D}low")
            ]),
            None
        );
    }

    #[test]
    fn a_cut_description_can_be_rejected_and_never_allowed() {
        let options = vec![
            option_of("allow", PermissionOptionKind::AllowOnce),
            option_of("always", PermissionOptionKind::AllowAlways),
            option_of("reject", PermissionOptionKind::RejectOnce),
        ];
        let whole = PermissionRequest::new(Description::read("rm -rf build"), options.clone());
        let cut = PermissionRequest::new(Description::read(&"x".repeat(8193)), options.clone());
        let (Some(whole), Some(cut)) = (whole, cut) else {
            panic!("three options of their own can be told apart");
        };

        assert!(options.iter().all(|option| whole.can_be_chosen(option)));
        assert_eq!(
            options
                .iter()
                .map(|option| cut.can_be_chosen(option))
                .collect::<Vec<_>>(),
            [false, false, true]
        );
    }

    #[test]
    fn two_options_of_the_same_kind_are_refused() {
        assert_eq!(
            permission_with(vec![option("allow", "Allow"), option("again", "Reject")]),
            None
        );
    }

    fn permission_with(options: Vec<PermissionOption>) -> Option<PermissionRequest> {
        PermissionRequest::new(Description::read("rm -rf build"), options)
    }

    fn option_of(identifier: &str, kind: PermissionOptionKind) -> PermissionOption {
        PermissionOption {
            kind,
            ..option(identifier, identifier)
        }
    }

    fn numbered(count: usize) -> Vec<PermissionOption> {
        let kinds = [
            PermissionOptionKind::AllowOnce,
            PermissionOptionKind::AllowAlways,
            PermissionOptionKind::RejectOnce,
            PermissionOptionKind::RejectAlways,
        ];
        (1..=count)
            .map(|number| PermissionOption {
                kind: kinds[(number - 1) % kinds.len()],
                ..option(&number.to_string(), &format!("Option {number}"))
            })
            .collect()
    }

    fn rejecting(identifier: &str, name: &str) -> PermissionOption {
        PermissionOption {
            kind: PermissionOptionKind::RejectOnce,
            ..option(identifier, name)
        }
    }

    fn option(identifier: &str, name: &str) -> PermissionOption {
        PermissionOption {
            identifier: OptionIdentifier(identifier.to_owned()),
            name: name.to_owned(),
            kind: PermissionOptionKind::AllowOnce,
            takes_note: false,
        }
    }
}
