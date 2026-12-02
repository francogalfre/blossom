use toml_edit::{Item, Table};

use super::super::layout::Layout;
use super::super::text::{line_end, line_start};
use super::document::{block_end, header, is_ours, parse};
use super::meaning::Meaning;

pub(crate) struct Template {
    pub(super) text: String,
    pub(super) groups: Vec<Group>,
    pub(super) settings: Vec<Setting>,
}

pub(super) struct Group {
    pub(super) path: Vec<String>,
    pub(super) entries: Vec<Entry>,
}

pub(super) struct Entry {
    pub(super) lines: Vec<String>,
    pub(super) meaning: Meaning,
}

pub(super) struct Setting {
    pub(super) table: Vec<String>,
    pub(super) header: String,
    pub(super) key: String,
    pub(super) lines: Vec<String>,
    pub(super) meaning: Meaning,
}

impl Template {
    pub(crate) fn read(text: &str, layout: &Layout) -> Option<Self> {
        let document = parse(text).ok()?;
        let mut template = Self {
            text: text.to_owned(),
            groups: Vec::new(),
            settings: Vec::new(),
        };
        template.gather(text, document.as_table(), &mut Vec::new(), layout)?;
        (!template.groups.is_empty()).then_some(template)
    }

    pub(super) fn is_setting(&self, table: &[String], key: &str, item: &Item) -> bool {
        let meaning = Meaning::of_item(item);
        self.settings.iter().any(|setting| {
            setting.table == table
                && setting.key == key
                && meaning.as_ref() == Some(&setting.meaning)
        })
    }

    fn gather(
        &mut self,
        text: &str,
        table: &Table,
        path: &mut Vec<String>,
        layout: &Layout,
    ) -> Option<()> {
        for (key, item) in table.iter() {
            match item {
                Item::Value(value) => {
                    let header = header(table).filter(|_| !path.is_empty())?;
                    let start = table.key(key)?.span()?.start;
                    self.settings.push(Setting {
                        table: path.clone(),
                        header: text[line_start(text, header.start)..line_end(text, header.end)]
                            .to_owned(),
                        key: key.to_owned(),
                        lines: lines_of(text, start, value.span()?.end),
                        meaning: Meaning::of_value(value),
                    });
                }
                Item::Table(inner) if inner.is_dotted() => return None,
                Item::Table(inner) => {
                    path.push(key.to_owned());
                    self.gather(text, inner, path, layout)?;
                    path.pop();
                }
                Item::ArrayOfTables(array) => {
                    let mut entries = Vec::new();
                    for element in array.iter() {
                        if !is_ours(element, layout) {
                            return None;
                        }
                        entries.push(Entry {
                            lines: lines_of(text, header(element)?.start, block_end(element)),
                            meaning: Meaning::of_table(element),
                        });
                    }
                    path.push(key.to_owned());
                    self.groups.push(Group {
                        path: path.clone(),
                        entries,
                    });
                    path.pop();
                }
                Item::None => {}
            }
        }
        Some(())
    }
}

fn lines_of(text: &str, start: usize, end: usize) -> Vec<String> {
    text[line_start(text, start)..line_end(text, end)]
        .lines()
        .map(str::to_owned)
        .collect()
}
