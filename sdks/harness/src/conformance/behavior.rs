use blossom_protocol::plugin::NetworkResponse;

#[derive(Debug, Clone)]
pub(super) enum Behavior {
    Answering(NetworkResponse),
    Heading(NetworkResponse, &'static str),
    Echoing,
    Rotating(Vec<NetworkResponse>),
    Silent,
    Refusing,
}
