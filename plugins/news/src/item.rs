use std::collections::BTreeMap;

use blossom_plugin::{Refusal, network};

use crate::story::Story;

pub(crate) const HOST: &str = "hacker-news.firebaseio.com";
pub(crate) const FOUND: u16 = 200;

pub(crate) enum Item {
    Story(Story),
    Unreadable,
}

impl Item {
    pub(crate) fn of(identifier: u64) -> Option<Self> {
        let address = format!("https://{HOST}/v0/item/{identifier}.json");
        match network::get(&address, accepted()) {
            Ok(response) if response.status == FOUND => Some(
                serde_json::from_str(&response.body).map_or(Self::Unreadable, |story: Story| {
                    Self::Story(story.made_plain())
                }),
            ),
            Ok(_) | Err(Refusal::TooLarge) => Some(Self::Unreadable),
            Err(_) => None,
        }
    }
}

pub(crate) fn accepted() -> BTreeMap<String, String> {
    BTreeMap::from([("accept".to_owned(), "application/json".to_owned())])
}
