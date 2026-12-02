use std::borrow::Cow;

use saphyr_parser::{Event, Marker, Parser, ScalarStyle, Tag};

const DEEPEST_NESTING: usize = 64;
const NULLS: [&str; 4] = ["~", "null", "Null", "NULL"];

#[derive(Debug, Clone)]
pub(super) struct Node {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) anchor: usize,
    pub(super) tag: Option<String>,
    pub(super) is_flow: bool,
    pub(super) kind: Kind,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Kind {
    Mapping(Vec<Member>),
    Sequence(Vec<Node>),
    Scalar { text: String, is_plain: bool },
    Alias(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Member {
    pub(super) key: Node,
    pub(super) value: Node,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Malformed {
    NotYaml,
    Unclear,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.anchor == other.anchor && self.tag == other.tag && self.kind == other.kind
    }
}

impl Node {
    pub(super) fn members(&self) -> Option<&[Member]> {
        match &self.kind {
            Kind::Mapping(members) => Some(members),
            _ => None,
        }
    }

    pub(super) fn member(&self, key: &str) -> Option<&Member> {
        self.members()?
            .iter()
            .find(|member| member.key.text() == Some(key))
    }

    pub(super) fn text(&self) -> Option<&str> {
        match &self.kind {
            Kind::Scalar { text, .. } => Some(text),
            _ => None,
        }
    }

    pub(super) fn is_bare(&self) -> bool {
        self.anchor == 0 && self.tag.is_none()
    }

    pub(super) fn is_omitted(&self) -> bool {
        self.is_bare()
            && matches!(&self.kind, Kind::Scalar { text, is_plain: true } if text.is_empty())
    }

    pub(super) fn is_null(&self) -> bool {
        self.is_bare()
            && matches!(&self.kind, Kind::Scalar { text, is_plain: true } if text.is_empty() || NULLS.contains(&text.as_str()))
    }

    pub(super) fn is_block(&self) -> bool {
        !self.is_flow && matches!(self.kind, Kind::Mapping(_) | Kind::Sequence(_))
    }
}

pub(super) fn parse(text: &str) -> Result<Option<Node>, Malformed> {
    let mut parser = Parser::new_from_str(text);
    let mut positions = Positions::new(text);
    let mut stack: Vec<Frame> = Vec::new();
    let mut root = None;
    let mut documents = 0;
    while let Some(result) = parser.next_event() {
        let (event, span) = result.map_err(|_| Malformed::NotYaml)?;
        let start = positions.byte(span.start);
        let end = positions.byte(span.end);
        let is_mapping = matches!(event, Event::MappingStart(..));
        let node = match event {
            Event::DocumentStart(_) => {
                documents += 1;
                if documents > 1 {
                    return Err(Malformed::Unclear);
                }
                continue;
            }
            Event::StreamEnd => break,
            Event::Nothing | Event::StreamStart | Event::DocumentEnd => continue,
            Event::Scalar(value, style, anchor, tag) => Node {
                start,
                end: start + text[start..end].trim_end().len(),
                anchor,
                tag: named(tag),
                is_flow: false,
                kind: Kind::Scalar {
                    text: value.into_owned(),
                    is_plain: style == ScalarStyle::Plain,
                },
            },
            Event::Alias(anchor) => Node {
                start,
                end,
                anchor: 0,
                tag: None,
                is_flow: false,
                kind: Kind::Alias(anchor),
            },
            Event::SequenceStart(anchor, tag) | Event::MappingStart(anchor, tag) => {
                if stack.len() >= DEEPEST_NESTING {
                    return Err(Malformed::Unclear);
                }
                let is_flow = text[start..end].ends_with(['[', '{']);
                stack.push(Frame {
                    node: Node {
                        start: if is_flow { end - 1 } else { end },
                        end,
                        anchor,
                        tag: named(tag),
                        is_flow,
                        kind: if is_mapping {
                            Kind::Mapping(Vec::new())
                        } else {
                            Kind::Sequence(Vec::new())
                        },
                    },
                    key: None,
                });
                continue;
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let mut frame = stack.pop().ok_or(Malformed::NotYaml)?;
                if frame.node.is_flow {
                    frame.node.end = end;
                } else if let Kind::Sequence(items) = &frame.node.kind
                    && let Some(first) = items.first()
                    && let Some(dash) = text[..first.start].trim_end().strip_suffix('-')
                {
                    frame.node.start = dash.len();
                }
                frame.node
            }
        };
        match stack.last_mut() {
            Some(frame) => frame.attach(node)?,
            None => root = Some(node),
        }
    }
    Ok(root)
}

struct Frame {
    node: Node,
    key: Option<Node>,
}

impl Frame {
    fn attach(&mut self, node: Node) -> Result<(), Malformed> {
        self.node.end = self.node.end.max(node.end);
        match &mut self.node.kind {
            Kind::Sequence(items) => items.push(node),
            Kind::Mapping(members) => match self.key.take() {
                None => {
                    if node.text().is_some_and(|key| {
                        members.iter().any(|member| member.key.text() == Some(key))
                    }) {
                        return Err(Malformed::Unclear);
                    }
                    self.key = Some(node);
                }
                Some(key) => members.push(Member { key, value: node }),
            },
            Kind::Scalar { .. } | Kind::Alias(_) => return Err(Malformed::NotYaml),
        }
        Ok(())
    }
}

struct Positions<'text> {
    text: &'text str,
    index: usize,
    byte: usize,
}

impl<'text> Positions<'text> {
    fn new(text: &'text str) -> Self {
        Self {
            text,
            index: 0,
            byte: 0,
        }
    }

    fn byte(&mut self, marker: Marker) -> usize {
        if marker.index() < self.index {
            self.index = 0;
            self.byte = 0;
        }
        for character in self.text[self.byte..].chars() {
            if self.index == marker.index() {
                break;
            }
            self.byte += character.len_utf8();
            self.index += 1;
        }
        self.byte
    }
}

fn named(tag: Option<Cow<'_, Tag>>) -> Option<String> {
    tag.map(|tag| format!("{}{}", tag.handle, tag.suffix))
}
