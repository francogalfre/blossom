use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_infrastructure::plugin::Network;
use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};

use crate::sent::Sent;

const GET: &str = "GET";
const POST: &str = "POST";

pub struct Recorded {
    answers: BTreeMap<String, NetworkResponse>,
    asked: Mutex<Vec<String>>,
    sent: Mutex<Vec<Sent>>,
    wait: Duration,
}

impl Recorded {
    pub fn new(answers: impl IntoIterator<Item = (String, NetworkResponse)>) -> Self {
        Self {
            answers: answers.into_iter().collect(),
            asked: Mutex::new(Vec::new()),
            sent: Mutex::new(Vec::new()),
            wait: Duration::ZERO,
        }
    }

    pub fn waiting(self, wait: Duration) -> Self {
        Self { wait, ..self }
    }

    pub fn sent(&self) -> Vec<Sent> {
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Network for Recorded {
    fn fetch(
        &self,
        request: &NetworkRequest,
        _is_local: bool,
        time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request.url.clone());
        let sent = Sent {
            method: match request.post {
                Some(_) => POST.to_owned(),
                None => GET.to_owned(),
            },
            url: request.url.clone(),
            headers: request.headers.clone(),
            content_type: request.post.as_ref().map(|post| post.content_type.clone()),
            body: request.post.as_ref().map(|post| post.body.clone()),
        };
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(sent);
        thread::sleep(self.wait.min(time_limit));
        if self.wait >= time_limit {
            return Err(Refusal::Failed);
        }
        self.answers
            .get(&request.url)
            .cloned()
            .ok_or(Refusal::Failed)
    }
}
