use blossom_protocol::plugin::NetworkResponse;

#[derive(Debug, Clone)]
pub(super) enum Behavior {
    Answering(NetworkResponse),
    Rotating(Vec<NetworkResponse>),
    Silent,
    Refusing,
}
