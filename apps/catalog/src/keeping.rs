use std::fs;
use std::path::Path;

use blossom_application::plugin::PluginKind;
use blossom_infrastructure::catalog::digest;
use blossom_infrastructure::package::{MANIFEST, named_files};
use blossom_protocol::catalog::{CatalogAdapter, CatalogEntry, CatalogKind, MAXIMUM_MANIFEST_SIZE};

use crate::layout::Layout;
use crate::site::Site;

pub(crate) fn keep(
    layout: &Layout,
    site: &Site,
    plugins: &[CatalogEntry],
    adapters: &[CatalogAdapter],
) -> Result<(), Vec<String>> {
    let problems: Vec<String> = plugins
        .iter()
        .map(|entry| module(layout, site, entry))
        .chain(
            adapters
                .iter()
                .map(|adapter| package(layout, site, adapter)),
        )
        .filter_map(Result::err)
        .collect();
    match problems.is_empty() {
        true => Ok(()),
        false => Err(problems),
    }
}

fn module(layout: &Layout, site: &Site, entry: &CatalogEntry) -> Result<(), String> {
    let kind = match entry.kind {
        CatalogKind::Script => PluginKind::Script,
        _ => PluginKind::Module,
    };
    let path = layout.module(&entry.identifier, &entry.version, kind);
    let module = fetched(layout, site, &path, entry.size)?;
    is_named(layout, site, &path, &module, entry.size, &entry.sha256)?;
    written(&path, &module)
}

fn package(layout: &Layout, site: &Site, adapter: &CatalogAdapter) -> Result<(), String> {
    let folder = layout.package(&adapter.identifier, &adapter.version);
    let path = folder.join(MANIFEST);
    let manifest = fetched(layout, site, &path, adapter.size.min(MAXIMUM_MANIFEST_SIZE))?;
    if digest(&manifest) != adapter.sha256 {
        return Err(altered(layout, site, &path));
    }
    let files = named_files(&manifest)
        .ok_or_else(|| format!("{} is not a manifest Blossom can read", path.display()))?;
    written(&path, &manifest)?;
    for file in files {
        let path = folder.join(&file.path);
        let content = fetched(layout, site, &path, file.size)?;
        is_named(layout, site, &path, &content, file.size, &file.sha256)?;
        written(&path, &content)?;
    }
    Ok(())
}

fn fetched(layout: &Layout, site: &Site, path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let published = published_path(layout, path);
    site.fetch(&published, limit)?.ok_or_else(|| {
        format!("{site}{published} is named by the signed index and is not published")
    })
}

fn is_named(
    layout: &Layout,
    site: &Site,
    path: &Path,
    content: &[u8],
    size: u64,
    sha256: &str,
) -> Result<(), String> {
    match u64::try_from(content.len()).ok() == Some(size) && digest(content) == sha256 {
        true => Ok(()),
        false => Err(altered(layout, site, path)),
    }
}

fn altered(layout: &Layout, site: &Site, path: &Path) -> String {
    format!(
        "{site}{} is not the file the signed index names: a published version is kept as it was published, never built again",
        published_path(layout, path)
    )
}

fn written(path: &Path, content: &[u8]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    }
    fs::write(path, content).map_err(|error| format!("{}: {error}", path.display()))
}

fn published_path(layout: &Layout, path: &Path) -> String {
    path.strip_prefix(layout.public())
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}
