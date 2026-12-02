use serde_json::Value;

use super::super::layout::Layout;
use super::super::text::line_indent;
use super::document::{Kind, parse};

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
        let Kind::Object(events) = &root.member(layout.container())?.value.kind else {
            return None;
        };
        let mut read = Vec::new();
        for event in events {
            let Kind::Array(items) = &event.value.kind else {
                return None;
            };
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
            if template_items.is_empty() {
                return None;
            }
            read.push(TemplateEvent {
                key: event.key.clone(),
                items: template_items,
            });
        }
        (!read.is_empty()).then(|| Self {
            text: text.to_owned(),
            events: read,
        })
    }

    pub(super) fn event(&self, key: &str) -> Option<&TemplateEvent> {
        self.events.iter().find(|event| event.key == key)
    }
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
