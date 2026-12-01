use std::fmt;

use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, Visitor};

const MAXIMUM_ENTRIES: usize = 1000;

#[derive(Default)]
pub(crate) struct Listed {
    pub(crate) entries: Vec<(String, String)>,
    pub(crate) is_cut: bool,
}

struct ListedVisitor;

impl<'text> Deserialize<'text> for Listed {
    fn deserialize<Source: Deserializer<'text>>(source: Source) -> Result<Self, Source::Error> {
        source.deserialize_map(ListedVisitor)
    }
}

impl<'text> Visitor<'text> for ListedVisitor {
    type Value = Listed;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("names of packages with their ranges")
    }

    fn visit_map<Entries: MapAccess<'text>>(
        self,
        mut entries: Entries,
    ) -> Result<Listed, Entries::Error> {
        let mut listed = Listed::default();
        while let Some(name) = entries.next_key::<String>()? {
            if listed.entries.len() == MAXIMUM_ENTRIES {
                entries.next_value::<IgnoredAny>()?;
                listed.is_cut = true;
            } else {
                listed.entries.push((name, entries.next_value()?));
            }
        }
        Ok(listed)
    }
}
