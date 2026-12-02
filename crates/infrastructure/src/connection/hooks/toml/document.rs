use std::ops::Range;

use blossom_application::connection::HooksFault;
use toml_edit::{ArrayOfTables, Document, Item, Table, Value};

use super::super::layout::Layout;
use super::super::text::lines;

pub(super) fn parse(text: &str) -> Result<Document<&str>, HooksFault> {
    Document::parse(text).map_err(|_| HooksFault::NotToml)
}

pub(super) fn is_ours(table: &Table, layout: &Layout) -> bool {
    table
        .get("command")
        .and_then(Item::as_str)
        .is_some_and(|command| layout.is_ours(command))
}

pub(super) fn header(table: &Table) -> Option<Range<usize>> {
    table
        .span()
        .filter(|span| !table.is_dotted() && !span.is_empty())
}

pub(super) fn block_end(table: &Table) -> usize {
    table
        .iter()
        .map(|(_, item)| match item {
            Item::Value(value) => end_of(value),
            Item::Table(inner) => block_end(inner),
            Item::ArrayOfTables(array) => array.iter().map(block_end).max().unwrap_or(0),
            Item::None => 0,
        })
        .fold(header(table).map_or(0, |span| span.end), usize::max)
}

pub(super) fn body_end(table: &Table) -> usize {
    table
        .iter()
        .map(|(_, item)| match item {
            Item::Value(value) => end_of(value),
            Item::Table(inner) if inner.is_dotted() => body_end(inner),
            _ => 0,
        })
        .fold(header(table).map_or(0, |span| span.end), usize::max)
}

pub(super) fn value_lines(
    text: &str,
    table: &Table,
    key: &str,
    value: &Value,
) -> Option<Range<usize>> {
    let start = table.key(key)?.span()?.start;
    let end = value.span()?.end;
    Some(lines(text, start, end))
}

pub(super) fn table_at<'document>(
    root: &'document Table,
    path: &[String],
) -> Result<Option<&'document Table>, HooksFault> {
    let mut table = root;
    for key in path {
        match table.get(key) {
            None => return Ok(None),
            Some(Item::Table(inner)) => table = inner,
            Some(_) => return Err(HooksFault::NotUnderstood),
        }
    }
    Ok(Some(table))
}

pub(super) fn array_at<'document>(
    root: &'document Table,
    path: &[String],
) -> Result<Option<&'document ArrayOfTables>, HooksFault> {
    let (last, parents) = path.split_last().ok_or(HooksFault::NotUnderstood)?;
    match table_at(root, parents)?.and_then(|table| table.get(last)) {
        None => Ok(None),
        Some(Item::ArrayOfTables(array)) => Ok(Some(array)),
        Some(_) => Err(HooksFault::NotUnderstood),
    }
}

pub(super) fn count_ours(table: &Table, layout: &Layout) -> usize {
    table
        .iter()
        .map(|(_, item)| match item {
            Item::Table(inner) => count_ours(inner, layout),
            Item::ArrayOfTables(array) => array
                .iter()
                .map(|element| usize::from(is_ours(element, layout)) + count_ours(element, layout))
                .sum(),
            Item::Value(_) | Item::None => 0,
        })
        .sum()
}

fn end_of(value: &Value) -> usize {
    value.span().map_or(0, |span| span.end)
}
