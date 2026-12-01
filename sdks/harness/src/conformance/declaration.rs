use std::collections::BTreeSet;

use crate::member::Member;

#[derive(Debug, Default)]
pub(crate) struct Declaration {
    pub(crate) description: Option<String>,
    pub(crate) hidden: BTreeSet<String>,
}

impl Declaration {
    pub(crate) fn of(package: &str) -> Self {
        let member = Member::named(package);
        Self {
            hidden: member.hidden(),
            description: member.description,
        }
    }
}
