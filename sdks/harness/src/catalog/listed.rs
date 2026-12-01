use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub identifier: String,
    pub title: String,
}
