use std::io;
use std::time::Duration;

use blossom_protocol::plugin::{NetworkRequest, NetworkResponse, Refusal};
use ureq::unversioned::transport::DefaultConnector;
use ureq::{Agent, Error};

use super::network::{CONTENT_TYPE, MAXIMUM_BODY_SIZE, Network};
use crate::vetting::Vetting;

const USER_AGENT: &str = "blossom-plugin";

pub(super) struct Internet;

impl Network for Internet {
    fn fetch(
        &self,
        request: &NetworkRequest,
        is_local: bool,
        time_limit: Duration,
    ) -> Result<NetworkResponse, Refusal> {
        let configuration = Agent::config_builder()
            .max_redirects(0)
            .proxy(None)
            .https_only(!is_local)
            .http_status_as_error(false)
            .user_agent(USER_AGENT)
            .timeout_global(Some(time_limit))
            .build();
        let agent = Agent::with_parts(
            configuration,
            DefaultConnector::default(),
            Vetting { is_local },
        );

        let mut response = match &request.post {
            None => {
                let mut call = agent.get(&request.url);
                for (name, value) in &request.headers {
                    call = call.header(name, value);
                }
                call.call()
            }
            Some(post) => {
                let mut call = agent.post(&request.url);
                for (name, value) in &request.headers {
                    call = call.header(name, value);
                }
                call.header(CONTENT_TYPE, &post.content_type)
                    .send(post.body.as_str())
            }
        }
        .map_err(refusal)?;
        let body = response
            .body_mut()
            .with_config()
            .limit(MAXIMUM_BODY_SIZE)
            .read_to_string()
            .map_err(refusal)?;
        let headers = request
            .answer_headers
            .iter()
            .filter_map(|name| {
                let value = response.headers().get(name)?.to_str().ok()?;
                Some((name.clone(), value.to_owned()))
            })
            .collect();
        Ok(NetworkResponse {
            status: response.status().as_u16(),
            body,
            headers,
        })
    }
}

fn refusal(error: Error) -> Refusal {
    match error {
        Error::BodyExceedsLimit(_) => Refusal::TooLarge,
        Error::Io(error) if error.kind() == io::ErrorKind::PermissionDenied => Refusal::NotAllowed,
        Error::RequireHttpsOnly(_) => Refusal::NotAllowed,
        _ => Refusal::Failed,
    }
}
