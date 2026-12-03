use super::super::layout::{Layout, Shape};
use super::document::{Kind, Node};

const CONTAINER_OF_EVENTS: &str = "hooks";
const NAME_OF_THE_HOOK_OF_BLOSSOM: &str = "blossom";

pub(super) enum Class<'node> {
    Ours,
    Mixed {
        inner: &'node Node,
        ours: Vec<usize>,
    },
    Theirs,
}

impl Layout {
    pub(super) fn container(&self) -> &'static str {
        match self.shape {
            Shape::Grouped | Shape::Nested | Shape::Flat | Shape::Listed => CONTAINER_OF_EVENTS,
            Shape::Named => NAME_OF_THE_HOOK_OF_BLOSSOM,
        }
    }

    pub(super) fn classify<'node>(&self, item: &'node Node) -> Class<'node> {
        match self.shape {
            Shape::Flat => self.classify_hook(item),
            Shape::Grouped | Shape::Nested => self.classify_group(item),
            Shape::Named if item.member("hooks").is_some() => self.classify_group(item),
            Shape::Named => self.classify_hook(item),
            Shape::Listed => item
                .member("action")
                .map_or(Class::Theirs, |action| self.classify_hook(&action.value)),
        }
    }

    pub(super) fn is_whole_ours(&self, item: &Node) -> bool {
        matches!(self.classify(item), Class::Ours)
    }

    fn classify_hook<'node>(&self, hook: &'node Node) -> Class<'node> {
        if self.is_our_hook(hook) {
            Class::Ours
        } else {
            Class::Theirs
        }
    }

    fn classify_group<'node>(&self, group: &'node Node) -> Class<'node> {
        let Some(inner) = group.member("hooks").map(|member| &member.value) else {
            return Class::Theirs;
        };
        let Kind::Array(hooks) = &inner.kind else {
            return Class::Theirs;
        };
        let ours: Vec<usize> = hooks
            .iter()
            .enumerate()
            .filter(|(_, hook)| self.is_our_hook(hook))
            .map(|(index, _)| index)
            .collect();
        if ours.is_empty() {
            Class::Theirs
        } else if ours.len() == hooks.len() {
            Class::Ours
        } else {
            Class::Mixed { inner, ours }
        }
    }

    fn is_our_hook(&self, hook: &Node) -> bool {
        hook.member("command")
            .and_then(|command| command.value.text())
            .is_some_and(|command| self.is_ours(command))
    }
}
