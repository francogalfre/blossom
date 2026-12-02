use super::{CatalogAdapter, CatalogEntry, CatalogIntent, CatalogListing};
use crate::event::Event;
use crate::intent::Intent;
use crate::state::NotchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogTask {
    Read,
    Download(Box<CatalogEntry>),
    Fetch(Box<CatalogAdapter>),
}

pub fn catalog_tasks(
    previous_state: &NotchState,
    event: &Event,
    current_state: &NotchState,
) -> Vec<CatalogTask> {
    let previous = &previous_state.catalog;
    let current = &current_state.catalog;
    match event {
        Event::IntentReceived(Intent::ManageCatalog(CatalogIntent::Browse))
            if previous.listing != CatalogListing::Reading
                && current.listing == CatalogListing::Reading =>
        {
            vec![CatalogTask::Read]
        }
        Event::IntentReceived(Intent::ManageCatalog(CatalogIntent::Add(identifier)))
            if previous.adding.is_none() && current.adding.as_ref() == Some(identifier) =>
        {
            current
                .entry(identifier)
                .map(|entry| CatalogTask::Download(Box::new(entry.clone())))
                .into_iter()
                .collect()
        }
        Event::IntentReceived(Intent::ManageCatalog(CatalogIntent::Install(identifier)))
            if previous.installing.is_none() && current.installing.as_ref() == Some(identifier) =>
        {
            current
                .adapter(identifier)
                .map(|adapter| CatalogTask::Fetch(Box::new(adapter.clone())))
                .into_iter()
                .collect()
        }
        _ => Vec::new(),
    }
}
