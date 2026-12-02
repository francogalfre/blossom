use super::document::{Kind, Node};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Grouped,
    Flat,
    Listed,
}

#[derive(Debug, Clone)]
pub(crate) struct Layout {
    pub(crate) marker: String,
    pub(crate) shape: Shape,
}

pub(super) enum Class<'node> {
    Ours,
    Mixed {
        inner: &'node Node,
        ours: Vec<usize>,
    },
    Theirs,
}

impl Layout {
    pub(super) fn classify<'node>(&self, item: &'node Node) -> Class<'node> {
        match self.shape {
            Shape::Flat if self.is_our_hook(item) => Class::Ours,
            Shape::Listed
                if item
                    .member("action")
                    .is_some_and(|action| self.is_our_hook(&action.value)) =>
            {
                Class::Ours
            }
            Shape::Flat | Shape::Listed => Class::Theirs,
            Shape::Grouped => {
                let Some(inner) = item.member("hooks").map(|member| &member.value) else {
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
        }
    }

    pub(super) fn is_whole_ours(&self, item: &Node) -> bool {
        matches!(self.classify(item), Class::Ours)
    }

    fn is_our_hook(&self, hook: &Node) -> bool {
        hook.member("command")
            .and_then(|command| command.value.text())
            .is_some_and(|command| command.contains(&self.marker))
    }
}
