use blossom_plugin::{Refusal, network};

use crate::item::{FOUND, HOST, Item, accepted};

const SHOWN_STORIES: usize = 5;
const STORIES_IN_ONE_LOOK: usize = 2;

pub(crate) enum Unread {
    NotGranted,
    Unreachable,
    Unreadable,
}

#[derive(Default)]
pub(crate) struct Front {
    shown: Vec<u64>,
    read: Vec<(u64, Item)>,
}

impl Front {
    pub(crate) fn look(&mut self) -> Result<(), Unread> {
        let address = format!("https://{HOST}/v0/topstories.json");
        let body = match network::get(&address, accepted()) {
            Ok(response) if response.status == FOUND => response.body,
            Ok(_) => return Err(Unread::Unreachable),
            Err(Refusal::NotGranted) => return Err(Unread::NotGranted),
            Err(Refusal::TooLarge) => return Err(Unread::Unreadable),
            Err(_) => return Err(Unread::Unreachable),
        };
        let identifiers: Vec<u64> = serde_json::from_str(&body).map_err(|_| Unread::Unreadable)?;
        self.shown = identifiers.into_iter().take(SHOWN_STORIES).collect();
        let shown = &self.shown;
        self.read
            .retain(|(identifier, _)| shown.contains(identifier));
        let unread = shown
            .iter()
            .copied()
            .filter(|identifier| self.item(*identifier).is_none());
        let read_longest_ago = self.read.iter().map(|(identifier, _)| *identifier);
        let chosen: Vec<u64> = unread
            .chain(read_longest_ago)
            .take(STORIES_IN_ONE_LOOK)
            .collect();
        for identifier in chosen {
            if let Some(item) = Item::of(identifier) {
                self.read.retain(|(read, _)| *read != identifier);
                self.read.push((identifier, item));
            }
        }
        Ok(())
    }

    pub(crate) fn shown(&self) -> impl Iterator<Item = Option<&Item>> {
        self.shown.iter().map(|identifier| self.item(*identifier))
    }

    fn item(&self, identifier: u64) -> Option<&Item> {
        self.read
            .iter()
            .find(|(read, _)| *read == identifier)
            .map(|(_, item)| item)
    }
}
