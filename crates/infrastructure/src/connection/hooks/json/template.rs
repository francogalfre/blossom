use serde_json::Value;

use super::super::layout::{Layout, Shape};
use super::super::text::line_indent;
use super::document::{Kind, Node, parse};
use super::nest;

const VERSION: &str = "version";

pub(crate) struct Template {
    pub(super) text: String,
    pub(super) events: Vec<TemplateEvent>,
}

pub(super) struct TemplateEvent {
    pub(super) key: String,
    pub(super) items: Vec<TemplateItem>,
}

pub(super) struct TemplateItem {
    pub(super) text: String,
    pub(super) compact: String,
    pub(super) value: Value,
}

impl Template {
    pub(crate) fn read(text: &str, layout: &Layout) -> Option<Self> {
        let root = parse(text).ok()?;
        let Kind::Object(members) = &root.kind else {
            return None;
        };
        if !members
            .iter()
            .all(|member| member.key == layout.container() || member.key == VERSION)
        {
            return None;
        }
        let container = root.member(layout.container())?;
        let events = match layout.shape {
            Shape::Nested => nest::template_events(text, &container.value)?,
            _ => &container.value,
        };
        let read = match (&events.kind, layout.shape) {
            (Kind::Array(items), Shape::Listed) => vec![TemplateEvent {
                key: container.key.clone(),
                items: template_items(text, items, layout)?,
            }],
            (Kind::Object(events), Shape::Grouped | Shape::Nested | Shape::Flat | Shape::Named) => {
                let mut read = Vec::new();
                for event in events {
                    let Kind::Array(items) = &event.value.kind else {
                        return None;
                    };
                    read.push(TemplateEvent {
                        key: event.key.clone(),
                        items: template_items(text, items, layout)?,
                    });
                }
                read
            }
            _ => return None,
        };
        (!read.is_empty()).then(|| Self {
            text: text.to_owned(),
            events: read,
        })
    }

    pub(super) fn event(&self, key: &str) -> Option<&TemplateEvent> {
        self.events.iter().find(|event| event.key == key)
    }
}

fn template_items(text: &str, items: &[Node], layout: &Layout) -> Option<Vec<TemplateItem>> {
    let mut template_items = Vec::new();
    for item in items {
        if !layout.is_whole_ours(item) {
            return None;
        }
        let slice = &text[item.start..item.end];
        let value: Value = serde_json::from_str(slice).ok()?;
        template_items.push(TemplateItem {
            text: dedented(slice, line_indent(text, item.start)),
            compact: serde_json::to_string(&value).ok()?,
            value,
        });
    }
    (!template_items.is_empty()).then_some(template_items)
}

fn dedented(slice: &str, indent: &str) -> String {
    slice
        .split('\n')
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                line
            } else {
                line.strip_prefix(indent).unwrap_or(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
