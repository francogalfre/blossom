use std::collections::BTreeSet;

use blossom_application::catalog::{
    self, Catalog, CatalogEntry, CatalogListing, CatalogReport, Revocation,
};
use blossom_application::event::Event;
use blossom_application::intent::Intent;
use blossom_application::plugin::{
    Access, Contributions, PluginDescription, PluginIdentifier, PluginKind, PluginReport,
};
use blossom_application::reducer::reduce;
use blossom_application::state::NotchState;

use super::standing::CatalogStanding;
use super::{CatalogFailure, CatalogIntent, CatalogStatus, PluginCatalog};
use crate::plugin::Plugin;

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn named(name: &str) -> PluginIdentifier {
    PluginIdentifier(name.to_owned())
}

fn hosts(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn entry(digest: &str, asked: &[&str]) -> CatalogEntry {
    CatalogEntry {
        identifier: named("status"),
        version: "0.2.0".to_owned(),
        kind: PluginKind::Module,
        display_name: "Status".to_owned(),
        description: "Whether the services work.".to_owned(),
        logo: None,
        size: 2048,
        digest: digest.to_owned(),
        asks: Access {
            hosts: hosts(asked),
            ..Access::default()
        },
        credentials: Vec::new(),
        folders: Vec::new(),
        settings: Vec::new(),
        hidden: Vec::new(),
        asks_for_alerts: None,
        contributions: Contributions::default(),
        has_passed: true,
    }
}

fn installed(digest: &str, asked: &[&str]) -> Vec<Event> {
    vec![
        Event::PluginReported(PluginReport::Found(vec![named("status")])),
        Event::PluginReported(PluginReport::Described {
            identifier: named("status"),
            outcome: Ok(PluginDescription {
                contract_version: 1,
                asks_for_alerts: false,
                links: Default::default(),
                display_name: "Status".to_owned(),
                logo: None,
                digest: digest.to_owned(),
                credentials: Vec::new(),
                contributions: Contributions::default(),
                asks: Access {
                    hosts: hosts(asked),
                    ..Access::default()
                },
                folders: Vec::new(),
                settings: Vec::new(),
            }),
        }),
    ]
}

fn listed(events: Vec<Event>, entries: Vec<CatalogEntry>, revoked: Vec<Revocation>) -> NotchState {
    events
        .into_iter()
        .chain([
            Event::IntentReceived(Intent::ManageCatalog(catalog::CatalogIntent::Browse)),
            Event::CatalogReported(CatalogReport::Read(Ok(Catalog {
                sequence: 1,
                digest: "index 1".to_owned(),
                commit: COMMIT.to_owned(),
                entries,
                adapters: Vec::new(),
                revoked,
            }))),
        ])
        .fold(NotchState::default(), reduce)
}

#[test]
fn an_intent_about_the_catalog_names_its_plugin_for_the_core() {
    assert_eq!(
        catalog::CatalogIntent::from(CatalogIntent::Browse),
        catalog::CatalogIntent::Browse
    );
    assert_eq!(
        catalog::CatalogIntent::from(CatalogIntent::Add {
            plugin_identifier: "status".to_owned()
        }),
        catalog::CatalogIntent::Add(named("status"))
    );
}

#[test]
fn a_listed_entry_carries_what_it_asks_for_its_readme_and_what_more_it_asks_than_the_one_installed()
{
    let state = listed(
        installed("old", &["a.example.com"]),
        vec![entry("new", &["a.example.com", "b.example.com"])],
        Vec::new(),
    );

    let catalog = PluginCatalog::from(&state);

    assert!(matches!(catalog.status, CatalogStatus::Listed));
    let status = &catalog.entries[0];
    assert_eq!(status.tile.display_name, "Status");
    assert_eq!(status.network, ["a.example.com", "b.example.com"]);
    assert_eq!(
        status.readme,
        format!("https://github.com/galfrevn/blossom/blob/{COMMIT}/plugins/status/README.md")
    );
    let CatalogStanding::Replaces { more_network, .. } = &status.standing else {
        panic!("the installed plugin is not offered to be replaced");
    };
    assert_eq!(more_network, &["b.example.com"]);
}

#[test]
fn a_listed_entry_says_it_asks_for_alerts_only_when_its_entry_says_so() {
    let shown = [Some(true), Some(false), None].map(|asks_for_alerts| {
        let entry = CatalogEntry {
            asks_for_alerts,
            ..entry("new", &[])
        };
        let state = listed(Vec::new(), vec![entry], Vec::new());
        PluginCatalog::from(&state).entries[0].asks_for_alerts
    });

    assert_eq!(shown, [true, false, false]);
}

#[test]
fn a_revoked_plugin_says_why_and_a_failure_reaches_the_app() {
    let revocation = Revocation {
        digest: "old".to_owned(),
        identifier: "status".to_owned(),
        version: "0.1.0".to_owned(),
        reason: "It sent more than it said.".to_owned(),
    };
    let state = listed(installed("old", &[]), Vec::new(), vec![revocation]);

    let plugins = Plugin::all(&state.plugins);
    assert_eq!(
        plugins[0].revocation.as_deref(),
        Some("It sent more than it said.")
    );

    let refused = reduce(
        reduce(
            NotchState::default(),
            Event::IntentReceived(Intent::ManageCatalog(catalog::CatalogIntent::Browse)),
        ),
        Event::CatalogReported(CatalogReport::Read(Err(catalog::CatalogFailure::Older {
            accepted: 4,
            served: 3,
        }))),
    );
    assert_eq!(refused.catalog.listing, CatalogListing::Closed);
    assert!(matches!(
        PluginCatalog::from(&refused).failure,
        Some(CatalogFailure::Older {
            accepted: 4,
            served: 3
        })
    ));
}
