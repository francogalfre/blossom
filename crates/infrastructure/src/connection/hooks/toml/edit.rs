use std::collections::BTreeMap;
use std::ops::Range;

use blossom_application::connection::{Hooks, HooksFault};
use toml_edit::{Item, Table, Value};

use super::super::layout::Layout;
use super::super::text::{content_end, cut, inserted, is_blank, joined, line_end, lines, newline};
use super::super::verdict::Verdict;
use super::document::{
    array_at, block_end, body_end, count_ours, header, is_ours, parse, table_at, value_lines,
};
use super::meaning::Meaning;
use super::template::Template;

pub(crate) fn inspect(text: &str, template: &Template, layout: &Layout) -> Hooks {
    if is_blank(text) {
        return Hooks::Absent;
    }
    match verdict(text, template, layout) {
        Ok(Hooks::Complete) => Hooks::Complete,
        Ok(hooks) => match rewritten(text, template, layout) {
            Ok(_) => hooks,
            Err(fault) => Hooks::LeftAlone(fault),
        },
        Err(fault) => Hooks::LeftAlone(fault),
    }
}

pub(crate) fn installed(
    text: &str,
    template: &Template,
    layout: &Layout,
) -> Result<Option<String>, HooksFault> {
    if is_blank(text) {
        return Ok(Some(template.text.clone()));
    }
    if verdict(text, template, layout)? == Hooks::Complete {
        return Ok(None);
    }
    rewritten(text, template, layout).map(Some)
}

pub(crate) fn removed(
    text: &str,
    layout: &Layout,
    template: Option<&Template>,
) -> Result<Option<String>, HooksFault> {
    if is_blank(text) {
        return Ok(None);
    }
    let before = parse(text)?;
    let ranges = stripped(text, before.as_table(), layout, template)?;
    if ranges.is_empty() {
        return Ok(None);
    }
    let written = cut(text, ranges);
    let after = parse(&written).map_err(|_| HooksFault::NotUnderstood)?;
    if count_ours(after.as_table(), layout) > 0
        || essence(before.as_table(), layout, template)
            != essence(after.as_table(), layout, template)
    {
        return Err(HooksFault::NotUnderstood);
    }
    Ok(Some(written))
}

fn verdict(text: &str, template: &Template, layout: &Layout) -> Result<Hooks, HooksFault> {
    let document = parse(text)?;
    let root = document.as_table();
    let mut verdict = Verdict::default();
    let mut counted = 0;
    for group in &template.groups {
        let ours: Vec<Meaning> = array_at(root, &group.path)?
            .map(|array| {
                array
                    .iter()
                    .filter(|element| is_ours(element, layout))
                    .map(Meaning::of_table)
                    .collect()
            })
            .unwrap_or_default();
        counted += ours.len();
        let expected: Vec<Meaning> = group
            .entries
            .iter()
            .map(|entry| entry.meaning.clone())
            .collect();
        verdict.weigh(&ours, &expected);
    }
    if count_ours(root, layout) > counted {
        verdict.finds_strays();
    }
    for setting in &template.settings {
        match table_at(root, &setting.table)?.and_then(|table| table.get(&setting.key)) {
            None => verdict.lacks_a_setting(),
            Some(item) if Meaning::of_item(item).as_ref() == Some(&setting.meaning) => {}
            Some(_) => return Err(HooksFault::TurnedOff),
        }
    }
    Ok(verdict.hooks())
}

fn rewritten(text: &str, template: &Template, layout: &Layout) -> Result<String, HooksFault> {
    let before = parse(text)?;
    let stripped_text = cut(text, stripped(text, before.as_table(), layout, None)?);
    let written = if is_blank(&stripped_text) {
        template.text.clone()
    } else {
        let stripped_document = parse(&stripped_text).map_err(|_| HooksFault::NotUnderstood)?;
        inserted(
            &stripped_text,
            additions(&stripped_text, stripped_document.as_table(), template)?,
        )
    };
    let after = parse(&written).map_err(|_| HooksFault::NotUnderstood)?;
    if essence(before.as_table(), layout, Some(template))
        != essence(after.as_table(), layout, Some(template))
        || verdict(&written, template, layout)? != Hooks::Complete
    {
        return Err(HooksFault::NotUnderstood);
    }
    Ok(written)
}

fn additions(
    text: &str,
    root: &Table,
    template: &Template,
) -> Result<Vec<(usize, String)>, HooksFault> {
    let newline = newline(text);
    let end = match block_end(root) {
        0 => content_end(text, text.len()).unwrap_or(0),
        end => line_end(text, end),
    };
    let mut insertions = Vec::new();
    let mut created: Vec<&[String]> = Vec::new();
    for setting in &template.settings {
        let table = table_at(root, &setting.table)?;
        if table.is_some_and(|table| table.contains_key(&setting.key)) {
            continue;
        }
        match table {
            Some(table) if header(table).is_some() => insertions.push((
                line_end(text, body_end(table)),
                joined(&setting.lines, newline),
            )),
            Some(table) if table.is_dotted() => return Err(HooksFault::NotUnderstood),
            _ => {
                if !created.contains(&setting.table.as_slice()) {
                    created.push(&setting.table);
                    insertions.push((end, format!("{newline}{newline}{}", setting.header)));
                }
                insertions.push((end, joined(&setting.lines, newline)));
            }
        }
    }
    for group in &template.groups {
        let parent = &group.path[..group.path.len() - 1];
        let point = match array_at(root, &group.path)?.and_then(|array| array.iter().last()) {
            Some(last) => line_end(text, block_end(last)),
            None => match table_at(root, parent)?.filter(|table| header(table).is_some()) {
                Some(table) => line_end(text, body_end(table)),
                None => end,
            },
        };
        for entry in &group.entries {
            insertions.push((point, format!("{newline}{}", joined(&entry.lines, newline))));
        }
    }
    Ok(insertions)
}

fn stripped(
    text: &str,
    root: &Table,
    layout: &Layout,
    template: Option<&Template>,
) -> Result<Vec<Range<usize>>, HooksFault> {
    let mut stripping = Stripping {
        text,
        layout,
        template,
        ranges: Vec::new(),
    };
    stripping.table(root, &mut Vec::new(), false)?;
    Ok(stripping.ranges)
}

struct Stripping<'reading> {
    text: &'reading str,
    layout: &'reading Layout,
    template: Option<&'reading Template>,
    ranges: Vec<Range<usize>>,
}

#[derive(Default)]
struct Left {
    remains: bool,
    is_emptied: bool,
}

impl Stripping<'_> {
    fn table(
        &mut self,
        table: &Table,
        path: &mut Vec<String>,
        has_removable_header: bool,
    ) -> Result<Left, HooksFault> {
        let mut left = Left::default();
        let mut values = Vec::new();
        for (key, item) in table.iter() {
            match item {
                Item::Value(value) => {
                    if holds_ours(value, self.layout) {
                        return Err(HooksFault::NotUnderstood);
                    }
                    let range = value_lines(self.text, table, key, value)
                        .ok_or(HooksFault::NotUnderstood)?;
                    let is_setting = self
                        .template
                        .is_some_and(|template| template.is_setting(path, key, item));
                    values.push((range, is_setting));
                }
                Item::Table(inner) => {
                    path.push(key.to_owned());
                    let inner_left = self.table(inner, path, header(inner).is_some())?;
                    path.pop();
                    left.remains |= inner_left.remains;
                    left.is_emptied |= inner_left.is_emptied;
                }
                Item::ArrayOfTables(array) => {
                    path.push(key.to_owned());
                    for element in array.iter() {
                        if is_ours(element, self.layout) {
                            let start = header(element).ok_or(HooksFault::NotUnderstood)?.start;
                            self.ranges
                                .push(lines(self.text, start, block_end(element)));
                            left.is_emptied = true;
                        } else {
                            self.table(element, path, false)?;
                            left.remains = true;
                        }
                    }
                    path.pop();
                }
                Item::None => {}
            }
        }
        if !left.is_emptied || left.remains {
            left.remains |= !values.is_empty();
            return Ok(left);
        }
        let settings: Vec<Range<usize>> = values
            .iter()
            .filter(|(_, is_setting)| *is_setting)
            .map(|(range, _)| range.clone())
            .collect();
        left.remains = settings.len() < values.len();
        self.ranges.extend(settings);
        if let Some(header) = header(table).filter(|_| has_removable_header && !left.remains) {
            self.ranges.push(lines(self.text, header.start, header.end));
        }
        Ok(left)
    }
}

fn holds_ours(value: &Value, layout: &Layout) -> bool {
    let Value::Array(array) = value else {
        return false;
    };
    array.iter().any(|item| match item {
        Value::InlineTable(table) => table
            .get("command")
            .and_then(Value::as_str)
            .is_some_and(|command| layout.is_ours(command)),
        other => holds_ours(other, layout),
    })
}

fn essence(root: &Table, layout: &Layout, template: Option<&Template>) -> Option<Meaning> {
    essence_of(root, &mut Vec::new(), layout, template)
}

fn essence_of(
    table: &Table,
    path: &mut Vec<String>,
    layout: &Layout,
    template: Option<&Template>,
) -> Option<Meaning> {
    let mut members = BTreeMap::new();
    for (key, item) in table.iter() {
        path.push(key.to_owned());
        let meaning = match item {
            Item::Value(_)
                if template.is_some_and(|template| {
                    template.is_setting(&path[..path.len() - 1], key, item)
                }) =>
            {
                None
            }
            Item::Value(value) => Some(Meaning::of_value(value)),
            Item::Table(inner) => essence_of(inner, path, layout, template),
            Item::ArrayOfTables(array) => {
                let kept: Vec<Meaning> = array
                    .iter()
                    .filter(|element| !is_ours(element, layout))
                    .map(|element| {
                        essence_of(element, path, layout, template)
                            .unwrap_or_else(|| Meaning::Table(BTreeMap::new()))
                    })
                    .collect();
                (!kept.is_empty()).then_some(Meaning::List(kept))
            }
            Item::None => None,
        };
        path.pop();
        if let Some(meaning) = meaning {
            members.insert(key.to_owned(), meaning);
        }
    }
    (!members.is_empty()).then_some(Meaning::Table(members))
}
