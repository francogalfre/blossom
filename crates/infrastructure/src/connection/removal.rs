use std::fs;
use std::path::{Path, PathBuf};

use blossom_application::connection::{HooksFault, IncludedAdapter};

use super::backup::Backups;
use super::file;
use super::hooks::{Layout, removed};
use super::location::Location;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HooksRemoval {
    pub adapter: IncludedAdapter,
    pub path: PathBuf,
    pub fault: Option<HooksFault>,
}

pub fn blossom_hooks(home: &Path) -> Vec<HooksRemoval> {
    IncludedAdapter::ALL
        .into_iter()
        .filter_map(|adapter| {
            let location = Location::of(adapter);
            let path = home.join(location.target?);
            let layout = location.layout(adapter);
            let fault =
                match file::read(&path).and_then(|contents| removed(contents.text(), &layout)) {
                    Ok(Some(_)) => None,
                    Ok(None) => return None,
                    Err(fault) => {
                        let written = layout.marker.replace('"', "\\\"");
                        let mentions = fs::read(&path)
                            .is_ok_and(|bytes| String::from_utf8_lossy(&bytes).contains(&written));
                        if !mentions {
                            return None;
                        }
                        Some(fault)
                    }
                };
            Some(HooksRemoval {
                adapter,
                path,
                fault,
            })
        })
        .collect()
}

pub fn take_out_blossom_hooks(home: &Path, adapter: IncludedAdapter) -> Result<(), HooksFault> {
    let location = Location::of(adapter);
    let Some(target) = location.target else {
        return Ok(());
    };
    take_out(home, adapter, &home.join(target), &location.layout(adapter))
}

pub(super) fn take_out(
    home: &Path,
    adapter: IncludedAdapter,
    path: &Path,
    layout: &Layout,
) -> Result<(), HooksFault> {
    let contents = file::read(path)?;
    if let Some(text) = removed(contents.text(), layout)? {
        file::write(path, &contents, &text, &Backups::of(home, adapter.name()))?;
    }
    Ok(())
}
