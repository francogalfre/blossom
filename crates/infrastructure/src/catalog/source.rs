use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_application::catalog::{
    Catalog, CatalogAdapter, CatalogEntry, CatalogFailure, CatalogReport, CatalogTask,
};
use blossom_application::event::Event;
use blossom_application::package::PackageFile;
use blossom_application::ports::{CatalogSource, EventSink};
use blossom_protocol::catalog::{MAXIMUM_INDEX_SIZE, MAXIMUM_MANIFEST_SIZE, SIGNATURE_LENGTH};
use ureq::unversioned::transport::DefaultConnector;
use ureq::{Agent, Error};

use super::address::CatalogAddress;
use super::digest::digest;
use super::read;
use super::signature::is_configured;
use crate::package::{MANIFEST, named_files};
use crate::plugin::text::{MAXIMUM_DETAIL_LENGTH, flattened};
use crate::vetting::Vetting;

const USER_AGENT: &str = "blossom";
const INDEX_TIME: Duration = Duration::from_secs(15);
const MODULE_TIME: Duration = Duration::from_secs(60);
const NOT_FOUND: u16 = 404;
const LATE: &str = "it did not answer in time";
const NOT_PUBLIC: &str = "its name leads to an address that is not public";

pub struct HttpsCatalog {
    address: Option<CatalogAddress>,
    keys: Vec<String>,
    lowest_sequence: u64,
    sink: Mutex<Option<EventSink>>,
}

impl HttpsCatalog {
    pub fn new(address: Option<&str>, keys: &[&str], lowest_sequence: u64) -> Self {
        Self {
            address: address.and_then(CatalogAddress::parsed),
            keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            lowest_sequence,
            sink: Mutex::new(None),
        }
    }
}

impl CatalogSource for HttpsCatalog {
    fn start(&self, sink: EventSink) {
        *self.sink.lock().unwrap_or_else(PoisonError::into_inner) = Some(sink);
    }

    fn perform(&self, task: CatalogTask) {
        let sink = self
            .sink
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(sink) = sink else {
            return;
        };
        let keys: Vec<&str> = self.keys.iter().map(String::as_str).collect();
        let address = self.address.clone().filter(|_| is_configured(&keys));
        let keys = self.keys.clone();
        let lowest_sequence = self.lowest_sequence;
        thread::spawn(move || {
            let report = match task {
                CatalogTask::Read => {
                    CatalogReport::Read(index(address.as_ref(), &keys).and_then(|catalog| {
                        match catalog.sequence < lowest_sequence {
                            true => Err(CatalogFailure::Older {
                                accepted: lowest_sequence,
                                served: catalog.sequence,
                            }),
                            false => Ok(catalog),
                        }
                    }))
                }
                CatalogTask::Download(entry) => CatalogReport::Downloaded {
                    outcome: module(address.as_ref(), &entry),
                    entry,
                },
                CatalogTask::Fetch(adapter) => CatalogReport::Fetched {
                    outcome: package(address.as_ref(), &adapter),
                    adapter,
                },
            };
            sink(vec![Event::CatalogReported(report)]);
        });
    }
}

fn index(address: Option<&CatalogAddress>, keys: &[String]) -> Result<Catalog, CatalogFailure> {
    let address = address.ok_or(CatalogFailure::Unconfigured)?;
    let index =
        fetch(address, &address.index(), MAXIMUM_INDEX_SIZE, INDEX_TIME).map_err(|failure| {
            match failure {
                CatalogFailure::Answered(NOT_FOUND) => CatalogFailure::Unpublished,
                failure => failure,
            }
        })?;
    let signature = fetch(
        address,
        &address.signature(),
        u64::try_from(SIGNATURE_LENGTH).unwrap_or(u64::MAX),
        INDEX_TIME,
    )?;
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    read(&index, &signature, &keys)
}

fn module(
    address: Option<&CatalogAddress>,
    entry: &CatalogEntry,
) -> Result<Arc<[u8]>, CatalogFailure> {
    let address = address.ok_or(CatalogFailure::Unconfigured)?;
    let module =
        fetch(address, &address.module(entry), entry.size, MODULE_TIME).map_err(|failure| {
            match failure {
                CatalogFailure::TooLarge => CatalogFailure::Altered,
                failure => failure,
            }
        })?;
    let is_the_one_named =
        u64::try_from(module.len()).ok() == Some(entry.size) && digest(&module) == entry.digest;
    match is_the_one_named {
        true => Ok(Arc::from(module)),
        false => Err(CatalogFailure::Altered),
    }
}

fn package(
    address: Option<&CatalogAddress>,
    adapter: &CatalogAdapter,
) -> Result<Arc<[PackageFile]>, CatalogFailure> {
    let address = address.ok_or(CatalogFailure::Unconfigured)?;
    let named = |path: &str, size: u64| {
        fetch(
            address,
            &address.package_file(adapter, path),
            size,
            MODULE_TIME,
        )
        .map_err(|failure| match failure {
            CatalogFailure::TooLarge => CatalogFailure::Altered,
            failure => failure,
        })
    };
    let manifest = named(MANIFEST, adapter.size.min(MAXIMUM_MANIFEST_SIZE))?;
    if digest(&manifest) != adapter.digest {
        return Err(CatalogFailure::Altered);
    }
    let listed = named_files(&manifest).ok_or_else(|| {
        CatalogFailure::Malformed("the manifest of the package cannot be read".to_owned())
    })?;
    let total = listed.iter().try_fold(
        u64::try_from(manifest.len()).unwrap_or(u64::MAX),
        |total, file| total.checked_add(file.size),
    );
    if total != Some(adapter.size) {
        return Err(CatalogFailure::Altered);
    }
    let mut files = vec![PackageFile {
        path: MANIFEST.to_owned(),
        content: manifest,
    }];
    for file in &listed {
        let content = named(&file.path, file.size)?;
        let is_the_one_named =
            u64::try_from(content.len()).ok() == Some(file.size) && digest(&content) == file.sha256;
        if !is_the_one_named {
            return Err(CatalogFailure::Altered);
        }
        files.push(PackageFile {
            path: file.path.clone(),
            content,
        });
    }
    Ok(Arc::from(files))
}

fn fetch(
    address: &CatalogAddress,
    url: &str,
    limit: u64,
    time: Duration,
) -> Result<Vec<u8>, CatalogFailure> {
    let configuration = Agent::config_builder()
        .max_redirects(0)
        .proxy(None)
        .https_only(!address.is_local)
        .http_status_as_error(false)
        .user_agent(USER_AGENT)
        .timeout_global(Some(time))
        .build();
    let agent = Agent::with_parts(
        configuration,
        DefaultConnector::default(),
        Vetting {
            is_local: address.is_local,
        },
    );
    let mut response = agent.get(url).call().map_err(unreachable)?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(CatalogFailure::Answered(status));
    }
    response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(|error| match error {
            Error::BodyExceedsLimit(_) => CatalogFailure::TooLarge,
            error => unreachable(error),
        })
}

fn unreachable(error: Error) -> CatalogFailure {
    let detail = match error {
        Error::Timeout(_) => LATE.to_owned(),
        Error::Io(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            NOT_PUBLIC.to_owned()
        }
        error => flattened(&error.to_string(), MAXIMUM_DETAIL_LENGTH),
    };
    CatalogFailure::Unreachable(detail)
}
