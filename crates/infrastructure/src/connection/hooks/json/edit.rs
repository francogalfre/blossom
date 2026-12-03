use blossom_application::connection::{Hooks, HooksFault};
use serde_json::Value;

use super::super::layout::{Layout, Shape};
use super::super::text::{is_blank, line_indent};
use super::super::verdict::Verdict;
use super::class::Class;
use super::document::{Kind, Malformed, Member, Node, parse};
use super::nest;
use super::template::{Template, TemplateEvent, TemplateItem};

const DEFAULT_UNIT: &str = "  ";

pub(crate) fn inspect(text: &str, template: &Template, layout: &Layout) -> Hooks {
    if is_blank(text) {
        return Hooks::Absent;
    }
    let root = match understood(text) {
        Ok(root) => root,
        Err(fault) => return Hooks::LeftAlone(fault),
    };
    let Some(hooks) = root.member(layout.container()) else {
        return Hooks::Absent;
    };
    if layout.shape == Shape::Listed {
        return inspect_list(text, &hooks.value, template, layout);
    }
    let (container, lacks_the_switch) = if layout.shape == Shape::Nested {
        match nest::events(text, &hooks.value) {
            Ok(Some(events)) => (events, nest::lacks_the_switch(&hooks.value)),
            Ok(None) => return Hooks::Absent,
            Err(fault) => return Hooks::LeftAlone(fault),
        }
    } else {
        (&hooks.value, false)
    };
    let Kind::Object(events) = &container.kind else {
        return Hooks::LeftAlone(HooksFault::NotUnderstood);
    };
    let mut has_ours = false;
    let mut is_exact = true;
    let mut is_missing_some = false;
    for event in events {
        let Kind::Array(items) = &event.value.kind else {
            if template.event(&event.key).is_some() {
                return Hooks::LeftAlone(HooksFault::NotUnderstood);
            }
            continue;
        };
        let mut ours = Vec::new();
        for item in items {
            match layout.classify(item) {
                Class::Ours => ours.push(serde_json::from_str::<Value>(slice(text, item)).ok()),
                Class::Mixed { .. } => {
                    has_ours = true;
                    is_exact = false;
                }
                Class::Theirs => {}
            }
        }
        has_ours |= !ours.is_empty();
        let expected: Vec<Option<Value>> = template
            .event(&event.key)
            .map(|template_event| {
                template_event
                    .items
                    .iter()
                    .map(|item| Some(item.value.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if ours.is_empty() && !expected.is_empty() {
            is_missing_some = true;
        } else if ours != expected {
            is_exact = false;
        }
    }
    let absent_events = template
        .events
        .iter()
        .any(|template_event| !events.iter().any(|event| event.key == template_event.key));
    match (
        has_ours,
        is_exact,
        is_missing_some || absent_events || lacks_the_switch,
    ) {
        (false, _, _) => Hooks::Absent,
        (true, true, false) => Hooks::Complete,
        (true, true, true) => Hooks::Partial,
        (true, false, _) => Hooks::Outdated,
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
    match inspect(text, template, layout) {
        Hooks::Complete => return Ok(None),
        Hooks::LeftAlone(fault) => return Err(fault),
        _ => {}
    }
    rewritten(text, Some(template), layout)
}

pub(crate) fn removed(text: &str, layout: &Layout) -> Result<Option<String>, HooksFault> {
    if is_blank(text) {
        return Ok(None);
    }
    rewritten(text, None, layout)
}

fn understood(text: &str) -> Result<Node, HooksFault> {
    let root = parse(text).map_err(|malformed| match malformed {
        Malformed::NotJson => HooksFault::NotJson,
        Malformed::Unclear => HooksFault::NotUnderstood,
    })?;
    if matches!(root.kind, Kind::Object(_)) {
        Ok(root)
    } else {
        Err(HooksFault::NotUnderstood)
    }
}

fn rewritten(
    text: &str,
    template: Option<&Template>,
    layout: &Layout,
) -> Result<Option<String>, HooksFault> {
    if layout.shape == Shape::Nested {
        return rewritten_nest(text, template, layout);
    }
    let root = understood(text)?;
    let style = Style::of(text, &root);
    let Kind::Object(members) = &root.kind else {
        return Err(HooksFault::NotUnderstood);
    };
    let Some(hooks) = members
        .iter()
        .find(|member| member.key == layout.container())
    else {
        let Some(template) = template else {
            return Ok(None);
        };
        let indent = child_indent(text, &root, &member_spans(members), &style);
        let added = if layout.shape == Shape::Listed {
            template
                .events
                .iter()
                .map(|event| fresh_member(event, &indent, &style))
                .collect()
        } else {
            vec![format!(
                "\"{}\": {}",
                layout.container(),
                fresh_object(&template.events, &indent, &style)
            )]
        };
        let rebuilt = rebuild(
            text,
            &root,
            &member_spans(members),
            members
                .iter()
                .enumerate()
                .map(|(index, member)| (index, member_text(text, member).to_owned()))
                .collect(),
            added,
            &style,
        );
        return Ok(Some(replaced(text, &root, &rebuilt)));
    };
    if layout.shape == Shape::Listed {
        let list = changed_list(text, &hooks.value, template, layout, &style)?;
        return Ok(list.map(|list| replaced(text, &hooks.value, &list)));
    }
    let Kind::Object(events) = &hooks.value.kind else {
        return Err(HooksFault::NotUnderstood);
    };
    let Some(change) = changed_events(text, &hooks.value, events, template, layout, &style)? else {
        return Ok(None);
    };
    let rebuilt = match change {
        EventsChange::Rewritten(events_text) => replaced(text, &hooks.value, &events_text),
        EventsChange::Emptied => {
            let kept = members
                .iter()
                .enumerate()
                .filter(|(_, member)| member.key != layout.container())
                .map(|(index, member)| (index, member_text(text, member).to_owned()))
                .collect();
            let rebuilt = rebuild(
                text,
                &root,
                &member_spans(members),
                kept,
                Vec::new(),
                &style,
            );
            replaced(text, &root, &rebuilt)
        }
    };
    Ok(Some(rebuilt))
}

fn rewritten_nest(
    text: &str,
    template: Option<&Template>,
    layout: &Layout,
) -> Result<Option<String>, HooksFault> {
    let root = understood(text)?;
    let style = Style::of(text, &root);
    let Kind::Object(members) = &root.kind else {
        return Err(HooksFault::NotUnderstood);
    };
    let root_spans = member_spans(members);
    let every_member = || {
        members
            .iter()
            .enumerate()
            .map(|(index, member)| (index, member_text(text, member).to_owned()))
    };
    let Some(position) = members
        .iter()
        .position(|member| member.key == layout.container())
    else {
        let Some(template) = template else {
            return Ok(None);
        };
        let indent = child_indent(text, &root, &root_spans, &style);
        let added = format!(
            "\"{}\": {}",
            layout.container(),
            fresh_nest(template, &indent, &style)
        );
        let rebuilt = rebuild(
            text,
            &root,
            &root_spans,
            every_member().collect(),
            vec![added],
            &style,
        );
        return Ok(Some(replaced(text, &root, &rebuilt)));
    };
    let hooks = &members[position].value;
    let Kind::Object(settings) = &hooks.kind else {
        return Err(HooksFault::NotUnderstood);
    };
    if template.is_some() {
        nest::events(text, hooks)?;
    }
    let spans = member_spans(settings);
    let indent = child_indent(text, hooks, &spans, &style);
    let mut kept: Vec<(usize, String)> = settings
        .iter()
        .enumerate()
        .map(|(index, member)| (index, member_text(text, member).to_owned()))
        .collect();
    let mut appended = Vec::new();
    let mut is_emptied = false;
    match settings
        .iter()
        .position(|member| member.key == nest::EVENTS)
    {
        None => {
            let Some(template) = template else {
                return Ok(None);
            };
            appended.push(format!(
                "\"{}\": {}",
                nest::EVENTS,
                fresh_object(&template.events, &indent, &style)
            ));
        }
        Some(index) => {
            let member = &settings[index];
            let Kind::Object(events) = &member.value.kind else {
                return Err(HooksFault::NotUnderstood);
            };
            match changed_events(text, &member.value, events, template, layout, &style)? {
                None => {}
                Some(EventsChange::Rewritten(events_text)) => {
                    kept[index].1 = format!(
                        "{}{events_text}",
                        &text[member.key_start..member.value.start]
                    );
                }
                Some(EventsChange::Emptied) => {
                    kept.retain(|(kept_index, _)| *kept_index != index);
                    is_emptied = true;
                }
            }
        }
    }
    if template.is_some() && nest::lacks_the_switch(hooks) {
        appended.insert(0, nest::SWITCH_ON.to_owned());
    }
    let is_unchanged = !is_emptied
        && appended.is_empty()
        && kept
            .iter()
            .all(|(index, member)| member == member_text(text, &settings[*index]));
    if is_unchanged {
        return Ok(None);
    }
    if is_emptied
        && kept
            .iter()
            .all(|(index, _)| nest::is_the_switch_on(text, &settings[*index]))
    {
        let without = every_member()
            .filter(|(index, _)| *index != position)
            .collect();
        let rebuilt = rebuild(text, &root, &root_spans, without, Vec::new(), &style);
        return Ok(Some(replaced(text, &root, &rebuilt)));
    }
    let rebuilt = rebuild(text, hooks, &spans, kept, appended, &style);
    Ok(Some(replaced(text, hooks, &rebuilt)))
}

fn fresh_nest(template: &Template, indent: &Indent, style: &Style) -> String {
    match indent {
        Indent::Inline => format!(
            "{{{}, \"{}\": {}}}",
            nest::SWITCH_ON,
            nest::EVENTS,
            fresh_object(&template.events, indent, style)
        ),
        Indent::Lines(indent) => {
            let inner = format!("{indent}{}", style.unit);
            let newline = style.newline;
            format!(
                "{{{newline}{inner}{},{newline}{inner}\"{}\": {}{newline}{indent}}}",
                nest::SWITCH_ON,
                nest::EVENTS,
                fresh_object(&template.events, &Indent::Lines(inner.clone()), style)
            )
        }
    }
}

enum EventsChange {
    Rewritten(String),
    Emptied,
}

fn changed_events(
    text: &str,
    hooks: &Node,
    events: &[Member],
    template: Option<&Template>,
    layout: &Layout,
    style: &Style,
) -> Result<Option<EventsChange>, HooksFault> {
    let event_indent = child_indent(text, hooks, &member_spans(events), style);
    let mut kept_events = Vec::new();
    let mut has_changed = false;
    for (event_index, event) in events.iter().enumerate() {
        let template_event = template.and_then(|template| template.event(&event.key));
        let Kind::Array(items) = &event.value.kind else {
            if template_event.is_some() {
                return Err(HooksFault::NotUnderstood);
            }
            kept_events.push((event_index, member_text(text, event).to_owned()));
            continue;
        };
        let mut kept_items = Vec::new();
        let mut has_removed = false;
        for (item_index, item) in items.iter().enumerate() {
            match layout.classify(item) {
                Class::Ours => has_removed = true,
                Class::Mixed { inner, ours } => {
                    has_removed = true;
                    kept_items.push((item_index, without(text, item, inner, &ours, style)));
                }
                Class::Theirs => kept_items.push((item_index, slice(text, item).to_owned())),
            }
        }
        let item_spans: Vec<(usize, usize)> =
            items.iter().map(|item| (item.start, item.end)).collect();
        let item_indent = child_indent(text, &event.value, &item_spans, style);
        let appended: Vec<String> = template_event
            .map(|template_event| {
                template_event
                    .items
                    .iter()
                    .map(|item| rendered(item, &item_indent, style))
                    .collect()
            })
            .unwrap_or_default();
        if !has_removed && appended.is_empty() {
            kept_events.push((event_index, member_text(text, event).to_owned()));
            continue;
        }
        has_changed = true;
        if kept_items.is_empty() && appended.is_empty() {
            continue;
        }
        let array = rebuild(text, &event.value, &item_spans, kept_items, appended, style);
        kept_events.push((
            event_index,
            format!("{}{array}", &text[event.key_start..event.value.start]),
        ));
    }
    let new_events: Vec<String> = template
        .map(|template| {
            template
                .events
                .iter()
                .filter(|template_event| {
                    !events.iter().any(|event| event.key == template_event.key)
                })
                .map(|template_event| fresh_member(template_event, &event_indent, style))
                .collect()
        })
        .unwrap_or_default();
    has_changed |= !new_events.is_empty();
    if !has_changed {
        return Ok(None);
    }
    if kept_events.is_empty() && new_events.is_empty() {
        return Ok(Some(EventsChange::Emptied));
    }
    Ok(Some(EventsChange::Rewritten(rebuild(
        text,
        hooks,
        &member_spans(events),
        kept_events,
        new_events,
        style,
    ))))
}

fn inspect_list(text: &str, list: &Node, template: &Template, layout: &Layout) -> Hooks {
    let Kind::Array(items) = &list.kind else {
        return Hooks::LeftAlone(HooksFault::NotUnderstood);
    };
    let ours: Vec<Option<Value>> = items
        .iter()
        .filter(|item| layout.is_whole_ours(item))
        .map(|item| serde_json::from_str::<Value>(slice(text, item)).ok())
        .collect();
    let expected: Vec<Option<Value>> = template
        .events
        .iter()
        .flat_map(|event| &event.items)
        .map(|item| Some(item.value.clone()))
        .collect();
    let mut verdict = Verdict::default();
    verdict.weigh(&ours, &expected);
    verdict.hooks()
}

fn changed_list(
    text: &str,
    list: &Node,
    template: Option<&Template>,
    layout: &Layout,
    style: &Style,
) -> Result<Option<String>, HooksFault> {
    let Kind::Array(items) = &list.kind else {
        return Err(HooksFault::NotUnderstood);
    };
    let kept: Vec<(usize, String)> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| !layout.is_whole_ours(item))
        .map(|(index, item)| (index, slice(text, item).to_owned()))
        .collect();
    let spans: Vec<(usize, usize)> = items.iter().map(|item| (item.start, item.end)).collect();
    let indent = child_indent(text, list, &spans, style);
    let appended: Vec<String> = template
        .into_iter()
        .flat_map(|template| &template.events)
        .flat_map(|event| &event.items)
        .map(|item| rendered(item, &indent, style))
        .collect();
    if kept.len() == items.len() && appended.is_empty() {
        return Ok(None);
    }
    Ok(Some(rebuild(text, list, &spans, kept, appended, style)))
}

fn without(text: &str, group: &Node, inner: &Node, ours: &[usize], style: &Style) -> String {
    let Kind::Array(hooks) = &inner.kind else {
        return slice(text, group).to_owned();
    };
    let spans: Vec<(usize, usize)> = hooks.iter().map(|hook| (hook.start, hook.end)).collect();
    let kept = hooks
        .iter()
        .enumerate()
        .filter(|(index, _)| !ours.contains(index))
        .map(|(index, hook)| (index, slice(text, hook).to_owned()))
        .collect();
    let array = rebuild(text, inner, &spans, kept, Vec::new(), style);
    format!(
        "{}{array}{}",
        &text[group.start..inner.start],
        &text[inner.end..group.end]
    )
}

struct Style {
    newline: &'static str,
    unit: String,
}

impl Style {
    fn of(text: &str, root: &Node) -> Self {
        let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let first_key = match &root.kind {
            Kind::Object(members) => members.first().map(|member| member.key_start),
            _ => None,
        };
        let unit = first_key
            .filter(|&key_start| text[root.start..key_start].contains('\n'))
            .and_then(|key_start| {
                line_indent(text, key_start).strip_prefix(line_indent(text, root.start))
            })
            .filter(|unit| !unit.is_empty())
            .unwrap_or(DEFAULT_UNIT)
            .to_owned();
        Self { newline, unit }
    }
}

enum Indent {
    Lines(String),
    Inline,
}

fn child_indent(text: &str, container: &Node, spans: &[(usize, usize)], style: &Style) -> Indent {
    match spans.first() {
        Some(&(first_start, _)) if text[container.start + 1..first_start].contains('\n') => {
            Indent::Lines(line_indent(text, first_start).to_owned())
        }
        Some(_) => Indent::Inline,
        None => Indent::Lines(format!(
            "{}{}",
            line_indent(text, container.start),
            style.unit
        )),
    }
}

fn rebuild(
    text: &str,
    container: &Node,
    spans: &[(usize, usize)],
    kept: Vec<(usize, String)>,
    appended: Vec<String>,
    style: &Style,
) -> String {
    let opening = &text[container.start..=container.start];
    let close = container.end - 1;
    let closing = &text[close..container.end];
    if kept.is_empty() && appended.is_empty() {
        return format!("{opening}{closing}");
    }
    let Some((first, last)) = spans.first().zip(spans.last()) else {
        let indent = line_indent(text, container.start);
        let newline = style.newline;
        let unit = &style.unit;
        return format!(
            "{opening}{newline}{indent}{unit}{}{newline}{indent}{closing}",
            appended.join(&format!(",{newline}{indent}{unit}"))
        );
    };
    let lead = &text[container.start + 1..first.0];
    let trail = &text[last.1..close];
    let before = |index: usize| &text[spans[index - 1].1..spans[index].0];
    let separator_of_appended = if spans.len() > 1 {
        before(spans.len() - 1).to_owned()
    } else {
        format!(",{lead}")
    };
    let mut body = String::new();
    for (position, (index, child)) in kept.iter().enumerate() {
        if position > 0 {
            body.push_str(before(*index));
        }
        body.push_str(child);
    }
    for child in appended {
        if !body.is_empty() {
            body.push_str(&separator_of_appended);
        }
        body.push_str(&child);
    }
    format!("{opening}{lead}{body}{trail}{closing}")
}

fn fresh_object(events: &[TemplateEvent], indent: &Indent, style: &Style) -> String {
    match indent {
        Indent::Inline => {
            let members: Vec<String> = events
                .iter()
                .map(|event| fresh_member(event, indent, style))
                .collect();
            format!("{{{}}}", members.join(", "))
        }
        Indent::Lines(indent) => {
            let inner = format!("{indent}{}", style.unit);
            let newline = style.newline;
            let members: Vec<String> = events
                .iter()
                .map(|event| fresh_member(event, &Indent::Lines(inner.clone()), style))
                .collect();
            format!(
                "{{{newline}{inner}{}{newline}{indent}}}",
                members.join(&format!(",{newline}{inner}"))
            )
        }
    }
}

fn fresh_member(event: &TemplateEvent, indent: &Indent, style: &Style) -> String {
    let key = serde_json::to_string(&event.key).unwrap_or_default();
    match indent {
        Indent::Inline => {
            let items: Vec<&str> = event
                .items
                .iter()
                .map(|item| item.compact.as_str())
                .collect();
            format!("{key}: [{}]", items.join(", "))
        }
        Indent::Lines(indent) => {
            let newline = style.newline;
            let inner = format!("{indent}{}", style.unit);
            let items: Vec<String> = event
                .items
                .iter()
                .map(|item| rendered(item, &Indent::Lines(inner.clone()), style))
                .collect();
            format!(
                "{key}: [{newline}{inner}{}{newline}{indent}]",
                items.join(&format!(",{newline}{inner}"))
            )
        }
    }
}

fn rendered(item: &TemplateItem, indent: &Indent, style: &Style) -> String {
    match indent {
        Indent::Inline => item.compact.clone(),
        Indent::Lines(indent) => item
            .text
            .replace('\n', &format!("{}{indent}", style.newline)),
    }
}

fn member_spans(members: &[Member]) -> Vec<(usize, usize)> {
    members
        .iter()
        .map(|member| (member.key_start, member.value.end))
        .collect()
}

fn member_text<'text>(text: &'text str, member: &Member) -> &'text str {
    &text[member.key_start..member.value.end]
}

fn slice<'text>(text: &'text str, node: &Node) -> &'text str {
    &text[node.start..node.end]
}

fn replaced(text: &str, node: &Node, replacement: &str) -> String {
    format!("{}{replacement}{}", &text[..node.start], &text[node.end..])
}
