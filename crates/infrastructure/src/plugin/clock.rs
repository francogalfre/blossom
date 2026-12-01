use blossom_protocol::plugin::{Moment, Refusal};

pub trait Clock: Send + Sync {
    fn now(&self) -> Result<Moment, Refusal>;
}
