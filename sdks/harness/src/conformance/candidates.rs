use std::collections::BTreeSet;

const HOME: &[u8] = b"~/";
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
    lowered
        .split(|byte| !is_host_byte(*byte))
        .filter(|run| run.len() <= LONGEST_HOST && run.contains(&b'.'))
        .flat_map(|run| {
            (0..run.len()).flat_map(move |start| {
                (start + 1..=run.len()).filter_map(move |end| host(&run[start..end]))
            })
        })
        .collect()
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
        && (2..=LONGEST_TOP_LABEL).contains(&top.len())
        && top.bytes().all(|byte| byte.is_ascii_lowercase());
    is_host.then(|| text.to_owned())
}

fn paths(module: &[u8]) -> BTreeSet<String> {
    module
        .windows(HOME.len())
        .enumerate()
        .filter(|(_, window)| *window == HOME)
        .flat_map(|(start, _)| {
            let rest = &module[start + HOME.len()..];
            let length = rest
                .iter()
                .position(|byte| !is_path_byte(*byte))
                .unwrap_or(rest.len());
            (1..=length).filter_map(move |end| path(&rest[..end]))
        })
        .collect()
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
