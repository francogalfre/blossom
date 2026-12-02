use super::described;
use super::entry::Entry;
use super::listed::Listed;
use crate::member::Member;

pub struct Located {
    pub identifier: String,
    pub version: String,
    member: Member,
}

impl Located {
    pub(super) fn new(identifier: String, member: Member) -> Self {
        Self {
            identifier,
            version: member.version.clone(),
            member,
        }
    }

    pub fn package(&self) -> &str {
        &self.member.name
    }

    pub fn listed(&self) -> Listed {
        let description = described(&self.member);
        Listed {
            entry: Entry::of(&self.member, self.identifier.clone(), &description),
            description,
        }
    }
}
