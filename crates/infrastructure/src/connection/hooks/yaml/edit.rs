use std::ops::Range;

use blossom_application::connection::{Hooks, HooksFault};

use super::super::layout::Layout;
use super::super::left::Left;
use super::super::text::{
    column, content_end, cut, inserted, is_blank, joined, line_end, line_start, lines, newline,
    reindented,
};
use super::super::verdict::Verdict;
use super::document::{Kind, Malformed, Member, Node, parse};
use super::template::Template;

const MERGE_KEY: &str = "<<";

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

pub(crate) fn removed(text: &str, layout: &Layout) -> Result<Option<String>, HooksFault> {
    if is_blank(text) {
        return Ok(None);
    }
    let before = understood(text)?;
    let ranges = stripped(text, before.as_ref(), layout)?;
    if ranges.is_empty() {
        return Ok(None);
    }
    let written = cut(text, ranges);
    let after = understood(&written).map_err(|_| HooksFault::NotUnderstood)?;
    if after
        .as_ref()
        .is_some_and(|root| count_ours(root, layout) > 0)
        || essence_of(before.as_ref(), layout) != essence_of(after.as_ref(), layout)
    {
        return Err(HooksFault::NotUnderstood);
    }
    Ok(Some(written))
}

pub(super) fn is_ours(node: &Node, layout: &Layout) -> bool {
    node.member("command")
        .and_then(|command| command.value.text())
        .is_some_and(|command| layout.is_ours(command))
}

fn understood(text: &str) -> Result<Option<Node>, HooksFault> {
    let root = parse(text).map_err(|malformed| match malformed {
        Malformed::NotYaml => HooksFault::NotYaml,
        Malformed::Unclear => HooksFault::NotUnderstood,
    })?;
    match root {
        None => Ok(None),
        Some(root) if root.is_null() => Ok(None),
        Some(root) if root.members().is_some() => Ok(Some(root)),
        Some(_) => Err(HooksFault::NotUnderstood),
    }
}

fn verdict(text: &str, template: &Template, layout: &Layout) -> Result<Hooks, HooksFault> {
    let root = understood(text)?;
    let mut verdict = Verdict::default();
    let mut counted = 0;
    for group in &template.groups {
        let ours: Vec<Node> = match &root {
            Some(root) => items_at(root, &group.path)?
                .iter()
                .filter(|item| is_ours(item, layout))
                .cloned()
                .collect(),
            None => Vec::new(),
        };
        counted += ours.len();
        verdict.weigh(&ours, &group.entries);
    }
    if root.as_ref().map_or(0, |root| count_ours(root, layout)) > counted {
        verdict.finds_strays();
    }
    Ok(verdict.hooks())
}

fn rewritten(text: &str, template: &Template, layout: &Layout) -> Result<String, HooksFault> {
    let before = understood(text)?;
    let stripped_text = cut(text, stripped(text, before.as_ref(), layout)?);
    if is_blank(&stripped_text) {
        return Ok(template.text.clone());
    }
    let middle = understood(&stripped_text).map_err(|_| HooksFault::NotUnderstood)?;
    let mut merging = Merging {
        text: &stripped_text,
        template: &template.text,
        newline: newline(text),
        insertions: Vec::new(),
    };
    let target = match &middle {
        Some(root) => Target::Mapping(root),
        None => Target::Empty {
            point: content_end(&stripped_text, stripped_text.len()).unwrap_or(0),
            column: 0,
        },
    };
    merging.mapping(target, &template.root)?;
    let written = inserted(&stripped_text, merging.insertions);
    let after = understood(&written).map_err(|_| HooksFault::NotUnderstood)?;
    if essence_of(before.as_ref(), layout) != essence_of(after.as_ref(), layout)
        || verdict(&written, template, layout)? != Hooks::Complete
    {
        return Err(HooksFault::NotUnderstood);
    }
    Ok(written)
}

fn items_at<'node>(root: &'node Node, path: &[String]) -> Result<&'node [Node], HooksFault> {
    let mut node = root;
    for key in path {
        if node.is_null() {
            return Ok(&[]);
        }
        if node.members().is_none() {
            return Err(HooksFault::NotUnderstood);
        }
        match node.member(key) {
            Some(member) => node = &member.value,
            None => return Ok(&[]),
        }
    }
    match &node.kind {
        Kind::Sequence(items) => Ok(items),
        _ if node.is_null() => Ok(&[]),
        _ => Err(HooksFault::NotUnderstood),
    }
}

fn count_ours(node: &Node, layout: &Layout) -> usize {
    match &node.kind {
        Kind::Sequence(items) => items
            .iter()
            .map(|item| {
                if is_ours(item, layout) {
                    1
                } else {
                    count_ours(item, layout)
                }
            })
            .sum(),
        Kind::Mapping(members) => members
            .iter()
            .map(|member| count_ours(&member.value, layout))
            .sum(),
        Kind::Scalar { .. } | Kind::Alias(_) => 0,
    }
}

fn stripped(
    text: &str,
    root: Option<&Node>,
    layout: &Layout,
) -> Result<Vec<Range<usize>>, HooksFault> {
    let mut ranges = Vec::new();
    if let Some(root) = root {
        strip(text, root, layout, &mut ranges)?;
    }
    Ok(ranges)
}

fn strip(
    text: &str,
    node: &Node,
    layout: &Layout,
    ranges: &mut Vec<Range<usize>>,
) -> Result<Left, HooksFault> {
    let mut left = Left::default();
    match &node.kind {
        Kind::Sequence(items) => {
            for item in items {
                if is_ours(item, layout) {
                    let dash = (!node.is_flow)
                        .then(|| dash_line(text, item.start, column(text, node.start)))
                        .flatten()
                        .ok_or(HooksFault::NotUnderstood)?;
                    ranges.push(lines(text, dash, item.end));
                    left.is_emptied = true;
                } else {
                    strip(text, item, layout, ranges)?;
                    left.remains = true;
                }
            }
        }
        Kind::Mapping(members) => {
            for member in members {
                let inner = strip(text, &member.value, layout, ranges)?;
                if inner.is_emptied && !inner.remains {
                    if node.is_flow || !starts_its_line(text, member.key.start) {
                        return Err(HooksFault::NotUnderstood);
                    }
                    ranges.push(lines(text, member.key.start, member.key.end));
                    left.is_emptied = true;
                } else {
                    left.remains = true;
                }
            }
        }
        Kind::Scalar { .. } | Kind::Alias(_) => left.remains = true,
    }
    Ok(left)
}

fn dash_line(text: &str, item_start: usize, dash_column: usize) -> Option<usize> {
    let mut line = line_start(text, item_start);
    loop {
        let rest = &text[line..];
        let indent = rest.bytes().take_while(|&byte| byte == b' ').count();
        if indent == dash_column && rest[indent..].starts_with('-') && line + indent < item_start {
            return Some(line);
        }
        if line == 0 {
            return None;
        }
        line = line_start(text, line - 1);
    }
}

fn starts_its_line(text: &str, position: usize) -> bool {
    text[line_start(text, position)..position]
        .trim_start_matches('\u{feff}')
        .bytes()
        .all(|byte| byte == b' ')
}

enum Target<'node> {
    Mapping(&'node Node),
    Empty { point: usize, column: usize },
}

struct Merging<'text> {
    text: &'text str,
    template: &'text str,
    newline: &'static str,
    insertions: Vec<(usize, String)>,
}

impl Merging<'_> {
    fn mapping(&mut self, target: Target, wanted: &Node) -> Result<(), HooksFault> {
        let (point, key_column, members) = match target {
            Target::Mapping(node) => {
                let members = node
                    .members()
                    .filter(|_| node.is_block() && node.is_bare())
                    .filter(|members| {
                        !members
                            .iter()
                            .any(|member| member.key.text() == Some(MERGE_KEY))
                    })
                    .ok_or(HooksFault::NotUnderstood)?;
                let first = members.first().ok_or(HooksFault::NotUnderstood)?;
                if !starts_its_line(self.text, first.key.start) {
                    return Err(HooksFault::NotUnderstood);
                }
                (
                    line_end(self.text, node.end),
                    column(self.text, first.key.start),
                    members,
                )
            }
            Target::Empty { point, column } => (point, column, &[][..]),
        };
        let mut missing = String::new();
        for wanted_member in wanted.members().unwrap_or_default() {
            let key = wanted_member.key.text().ok_or(HooksFault::NotUnderstood)?;
            match members.iter().find(|member| member.key.text() == Some(key)) {
                Some(found) => self.member(found, wanted_member)?,
                None => {
                    let subtree = &self.template[line_start(self.template, wanted_member.key.start)
                        ..line_end(self.template, wanted_member.value.end)];
                    missing.push_str(&joined(
                        &reindented(
                            subtree,
                            column(self.template, wanted_member.key.start),
                            key_column,
                        ),
                        self.newline,
                    ));
                }
            }
        }
        if !missing.is_empty() {
            self.insertions.push((point, missing));
        }
        Ok(())
    }

    fn member(&mut self, found: &Member, wanted: &Member) -> Result<(), HooksFault> {
        let wanted_key_column = column(self.template, wanted.key.start);
        let found_key_column = column(self.text, found.key.start);
        let after_key = line_end(self.text, found.value.end.max(found.key.end));
        match &wanted.value.kind {
            Kind::Mapping(members) if found.value.is_omitted() => {
                let first = members.first().ok_or(HooksFault::NotUnderstood)?;
                let indent =
                    column(self.template, first.key.start).saturating_sub(wanted_key_column);
                self.mapping(
                    Target::Empty {
                        point: after_key,
                        column: found_key_column + indent,
                    },
                    &wanted.value,
                )
            }
            Kind::Mapping(_) => self.mapping(Target::Mapping(&found.value), &wanted.value),
            Kind::Sequence(items) => {
                let wanted_dash = column(self.template, wanted.value.start);
                let (point, dash) = if found.value.is_omitted() {
                    (
                        after_key,
                        found_key_column + wanted_dash.saturating_sub(wanted_key_column),
                    )
                } else if found.value.is_block()
                    && found.value.is_bare()
                    && matches!(found.value.kind, Kind::Sequence(_))
                {
                    (
                        line_end(self.text, found.value.end),
                        column(self.text, found.value.start),
                    )
                } else {
                    return Err(HooksFault::NotUnderstood);
                };
                let mut addition = String::new();
                for item in items {
                    let start = dash_line(self.template, item.start, wanted_dash)
                        .ok_or(HooksFault::NotUnderstood)?;
                    addition.push_str(&joined(
                        &reindented(
                            &self.template[start..line_end(self.template, item.end)],
                            wanted_dash,
                            dash,
                        ),
                        self.newline,
                    ));
                }
                self.insertions.push((point, addition));
                Ok(())
            }
            Kind::Scalar { .. } | Kind::Alias(_) => Err(HooksFault::NotUnderstood),
        }
    }
}

fn essence_of(root: Option<&Node>, layout: &Layout) -> Option<Node> {
    essence(root?, layout)
}

fn essence(node: &Node, layout: &Layout) -> Option<Node> {
    let kind = match &node.kind {
        Kind::Mapping(members) => {
            let kept: Vec<Member> = members
                .iter()
                .filter_map(|member| {
                    Some(Member {
                        key: member.key.clone(),
                        value: essence(&member.value, layout)?,
                    })
                })
                .collect();
            if kept.is_empty() {
                return None;
            }
            Kind::Mapping(kept)
        }
        Kind::Sequence(items) => {
            let kept: Vec<Node> = items
                .iter()
                .filter(|item| !is_ours(item, layout))
                .map(|item| essence(item, layout).unwrap_or_else(|| item.clone()))
                .collect();
            if kept.is_empty() {
                return None;
            }
            Kind::Sequence(kept)
        }
        _ if node.is_null() => return None,
        kind => kind.clone(),
    };
    Some(Node {
        start: node.start,
        end: node.end,
        anchor: node.anchor,
        tag: node.tag.clone(),
        is_flow: node.is_flow,
        kind,
    })
}
