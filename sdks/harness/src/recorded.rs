use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use blossom_infrastructure::plugin::Network;
use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};

pub struct Recorded {
    answers: BTreeMap<String, NetworkResponse>,
    asked: Mutex<Vec<String>>,
}

impl Recorded {
    pub fn new(answers: impl IntoIterator<Item = (String, NetworkResponse)>) -> Self {
        Self {
            answers: answers.into_iter().collect(),
            asked: Mutex::new(Vec::new()),
        }
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Network for Recorded {
    fn get(
        &self,
        request: &NetworkRequest,
        _is_local: bool,
        _time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request.url.clone());
        self.answers
            .get(&request.url)
            .cloned()
            .ok_or(Refusal::Failed)
    }
}
