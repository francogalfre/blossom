use std::fs;
use std::path::{Path, PathBuf};

use blossom_application::connection::{HooksFault, IncludedAdapter};

use super::backup::Backups;
use super::file;
use super::hooks::{Format, Layout, Template, removed};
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
            let fault = leftover(&path, &location.layout(adapter)?)?.err();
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
    let (Some(target), Some(layout)) = (location.target, location.layout(adapter)) else {
        return Ok(());
    };
    take_out(home, adapter.name(), &home.join(target), &layout, None)
}

pub(super) fn leftover(path: &Path, layout: &Layout) -> Option<Result<(), HooksFault>> {
    match file::read(path, layout.format)
        .and_then(|contents| removed(contents.text(), layout, None))
    {
        Ok(Some(_)) => Some(Ok(())),
        Ok(None) => None,
        Err(fault) => {
            let escaped = layout.marker.replace('"', "\\\"");
            fs::read(path)
                .is_ok_and(|bytes| {
                    let text = String::from_utf8_lossy(&bytes);
                    text.contains(&escaped) || text.contains(&layout.marker)
                })
                .then_some(Err(fault))
        }
    }
}

pub(super) fn take_out(
    home: &Path,
    name: &str,
    path: &Path,
    layout: &Layout,
    template: Option<&Template>,
) -> Result<(), HooksFault> {
    let contents = file::read(path, layout.format)?;
    if let Some(text) = removed(contents.text(), layout, template)? {
        let backups = Backups::of(home, name, layout.format.extension());
        if layout.format == Format::Module {
            file::delete(path, &contents, &backups)?;
        } else {
            file::write(path, &contents, &text, &backups)?;
        }
    }
    Ok(())
}
