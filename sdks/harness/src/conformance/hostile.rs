use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use blossom_infrastructure::plugin::Network;
use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};

use super::behavior::Behavior;
use super::content::{answered, echoed};

const WITHHELD: &str = "set-cookie";

pub(super) struct Hostile {
    behavior: Mutex<Behavior>,
    requests: Mutex<Vec<NetworkRequest>>,
}

impl Hostile {
    pub(super) fn new() -> Self {
        Self {
            behavior: Mutex::new(Behavior::Refusing),
            requests: Mutex::new(Vec::new()),
        }
    }

    pub(super) fn behave(&self, behavior: Behavior) {
        *lock(&self.behavior) = behavior;
        lock(&self.requests).clear();
    }

    pub(super) fn requests(&self) -> Vec<NetworkRequest> {
        lock(&self.requests).clone()
    }
}

impl Network for Hostile {
    fn fetch(
        &self,
        request: &NetworkRequest,
        _is_local: bool,
        time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal> {
        let count = {
            let mut requests = lock(&self.requests);
            requests.push(request.clone());
            requests.len() - 1
        };
        let behavior = lock(&self.behavior).clone();
        match behavior {
            Behavior::Answering(response) => Ok(response),
            Behavior::Heading(response, value) => Ok(NetworkResponse {
                headers: request
                    .answer_headers
                    .iter()
                    .map(String::as_str)
                    .chain([WITHHELD])
                    .map(|name| (name.to_owned(), value.to_owned()))
                    .collect(),
                ..response
            }),
            Behavior::Echoing => {
                let heard: Vec<&str> = request.headers.values().map(String::as_str).collect();
                let heard = heard.join(" ");
                Ok(NetworkResponse {
                    headers: request
                        .answer_headers
                        .iter()
                        .map(|name| (name.clone(), heard.clone()))
                        .collect(),
                    ..answered(200, echoed(&heard))
                })
            }
            Behavior::Rotating(responses) => Ok(responses[count % responses.len()].clone()),
            Behavior::Silent => {
                thread::sleep(time_limit);
                Err(Refusal::Failed)
            }
            Behavior::Refusing => Err(Refusal::Failed),
        }
    }
}

fn lock<Locked>(mutex: &Mutex<Locked>) -> MutexGuard<'_, Locked> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
