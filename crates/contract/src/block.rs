use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::TimedRow;
use blossom_protocol::plugin::{Button, Chip, Link, Meter, Row};
use blossom_protocol::plugin::{MAXIMUM_CODE_LENGTH, MAXIMUM_ITEM_COUNT};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "block", rename_all = "snake_case")]
pub enum Block {
    Rows {
        #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
        rows: Vec<Row>,
    },
    Chips {
        #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
        chips: Vec<Chip>,
    },
    Code {
        #[schemars(length(min = 1, max = MAXIMUM_CODE_LENGTH))]
        text: String,
    },
    Buttons {
        #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
        buttons: Vec<Button>,
    },
    Meters {
        #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
        meters: Vec<Meter>,
    },
    Links {
        #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
        links: Vec<Link>,
    },
    Timers {
        #[schemars(length(min = 1, max = MAXIMUM_ITEM_COUNT))]
        timers: Vec<TimedRow>,
    },
}
