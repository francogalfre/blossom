use blossom_application::connection::{Hooks, HooksFault};

use super::layout::Layout;

pub(crate) struct Template {
    text: String,
}

impl Template {
    pub(crate) fn read(text: &str, layout: &Layout) -> Option<Self> {
        layout.is_ours(text).then(|| Self {
            text: text.to_owned(),
        })
    }
}

pub(super) fn inspect(text: &str, template: &Template, layout: &Layout) -> Hooks {
    if text == template.text {
        Hooks::Complete
    } else if layout.is_ours(text) {
        Hooks::Outdated
    } else if text.trim().is_empty() {
        Hooks::Absent
    } else {
        Hooks::LeftAlone(HooksFault::NotUnderstood)
    }
}

pub(super) fn installed(
    text: &str,
    template: &Template,
    layout: &Layout,
) -> Result<Option<String>, HooksFault> {
    if text == template.text {
        Ok(None)
    } else if text.trim().is_empty() || layout.is_ours(text) {
        Ok(Some(template.text.clone()))
    } else {
        Err(HooksFault::NotUnderstood)
    }
}

pub(super) fn removed(text: &str, layout: &Layout) -> Option<String> {
    layout.is_ours(text).then(String::new)
}
