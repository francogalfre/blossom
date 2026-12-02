use std::collections::BTreeMap;

use toml_edit::{Item, Table, Value};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Meaning {
    Table(BTreeMap<String, Meaning>),
    List(Vec<Meaning>),
    Text(String),
    Integer(i64),
    Float(u64),
    Boolean(bool),
    Moment(String),
}

impl Meaning {
    pub(super) fn of_table(table: &Table) -> Self {
        Self::Table(
            table
                .iter()
                .filter_map(|(key, item)| Some((key.to_owned(), Self::of_item(item)?)))
                .collect(),
        )
    }

    pub(super) fn of_item(item: &Item) -> Option<Self> {
        match item {
            Item::None => None,
            Item::Value(value) => Some(Self::of_value(value)),
            Item::Table(table) => Some(Self::of_table(table)),
            Item::ArrayOfTables(array) => {
                Some(Self::List(array.iter().map(Self::of_table).collect()))
            }
        }
    }

    pub(super) fn of_value(value: &Value) -> Self {
        match value {
            Value::String(text) => Self::Text(text.value().clone()),
            Value::Integer(number) => Self::Integer(*number.value()),
            Value::Float(number) => Self::Float(number.value().to_bits()),
            Value::Boolean(flag) => Self::Boolean(*flag.value()),
            Value::Datetime(moment) => Self::Moment(moment.value().to_string()),
            Value::Array(array) => Self::List(array.iter().map(Self::of_value).collect()),
            Value::InlineTable(table) => Self::Table(
                table
                    .iter()
                    .map(|(key, value)| (key.to_owned(), Self::of_value(value)))
                    .collect(),
            ),
        }
    }
}
