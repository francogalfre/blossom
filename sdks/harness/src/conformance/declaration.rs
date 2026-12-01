use std::collections::BTreeSet;

use crate::workspace::Member;

#[derive(Debug, Default)]
pub(crate) struct Declaration {
    pub(crate) description: Option<String>,
    pub(crate) sends: BTreeSet<String>,
    pub(crate) hidden: BTreeSet<String>,
}

impl Declaration {
    pub(crate) fn of(package: &str) -> Self {
        let member = Member::named(package);
        Self {
            sends: member.sends(),
            hidden: member.hidden(),
            description: member.description,
        }
    }
}
