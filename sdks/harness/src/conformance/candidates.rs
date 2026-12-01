use std::collections::BTreeSet;

const HOME: &[u8] = b"~/";
const SCHEME_END: &[u8] = b"://";
const IPV4_LABELS: usize = 4;
const LONGEST_HOST: usize = 253;
const LONGEST_LABEL: usize = 63;
const LONGEST_TOP_LABEL: usize = 24;

#[derive(Debug, Default)]
pub(super) struct Candidates {
    pub(super) hosts: BTreeSet<String>,
    pub(super) paths: BTreeSet<String>,
}

impl Candidates {
    pub(super) fn of(module: &[u8]) -> Self {
        Self {
            hosts: hosts(module),
            paths: paths(module),
        }
    }
}

fn hosts(module: &[u8]) -> BTreeSet<String> {
    let lowered = module.to_ascii_lowercase();
    let named = lowered
        .split(|byte| !is_host_byte(*byte))
        .filter(|run| run.len() <= LONGEST_HOST && run.contains(&b'.'))
        .flat_map(|run| {
            (0..run.len()).flat_map(move |start| {
                (start + 1..=run.len()).filter_map(move |end| host(&run[start..end]))
            })
        });
    let addressed = after(&lowered, SCHEME_END, is_host_byte).filter_map(|prefix| {
        let text = std::str::from_utf8(prefix).ok()?;
        let is_host = !text.ends_with(['.', '-']);
        is_host.then(|| text.to_owned())
    });
    named.chain(addressed).collect()
}

fn host(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let labels: Vec<&str> = text.split('.').collect();
    let top = labels.last()?;
    let is_host = labels.len() > 1
        && labels.iter().all(|label| {
            !label.is_empty()
                && label.len() <= LONGEST_LABEL
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
        && ((2..=LONGEST_TOP_LABEL).contains(&top.len())
            && top.bytes().all(|byte| byte.is_ascii_lowercase())
            || labels.len() == IPV4_LABELS
                && labels.iter().all(|label| label.parse::<u8>().is_ok()));
    is_host.then(|| text.to_owned())
}

fn paths(module: &[u8]) -> BTreeSet<String> {
    after(module, HOME, is_path_byte).filter_map(path).collect()
}

fn after<'module>(
    module: &'module [u8],
    marker: &'module [u8],
    is_kept: fn(u8) -> bool,
) -> impl Iterator<Item = &'module [u8]> {
    module
        .windows(marker.len())
        .enumerate()
        .filter(move |(_, window)| *window == marker)
        .flat_map(move |(start, _)| {
            let rest = &module[start + marker.len()..];
            let length = rest
                .iter()
                .position(|byte| !is_kept(*byte))
                .unwrap_or(rest.len());
            (1..=length).map(move |end| &rest[..end])
        })
}

fn path(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let is_path =
        !text.ends_with('/') && !text.split('/').any(|name| matches!(name, "" | "." | ".."));
    is_path.then(|| format!("~/{text}"))
}

fn is_host_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')
}

fn is_path_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'/')
}
