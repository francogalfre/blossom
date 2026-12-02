use super::super::layout::Layout;
use super::document::{Kind, Node, parse};
use super::edit::is_ours;

pub(crate) struct Template {
    pub(super) text: String,
    pub(super) root: Node,
    pub(super) groups: Vec<Group>,
}

pub(super) struct Group {
    pub(super) path: Vec<String>,
    pub(super) entries: Vec<Node>,
}

impl Template {
    pub(crate) fn read(text: &str, layout: &Layout) -> Option<Self> {
        let root = parse(text).ok()??;
        let mut groups = Vec::new();
        gather(&root, &mut Vec::new(), layout, &mut groups)?;
        (!groups.is_empty()).then(|| Self {
            text: text.to_owned(),
            root,
            groups,
        })
    }
}

fn gather(
    node: &Node,
    path: &mut Vec<String>,
    layout: &Layout,
    groups: &mut Vec<Group>,
) -> Option<()> {
    if !node.is_block() || !node.is_bare() {
        return None;
    }
    match &node.kind {
        Kind::Mapping(members) => {
            for member in members {
                path.push(member.key.text()?.to_owned());
                gather(&member.value, path, layout, groups)?;
                path.pop();
            }
        }
        Kind::Sequence(items) => {
            if path.is_empty() || !items.iter().all(|item| is_ours(item, layout)) {
                return None;
            }
            groups.push(Group {
                path: path.clone(),
                entries: items.clone(),
            });
        }
        Kind::Scalar { .. } | Kind::Alias(_) => return None,
    }
    Some(())
}
