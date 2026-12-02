use blossom_domain::request;

#[uniffi::export]
pub fn can_be_sent(typed: String) -> bool {
    request::can_be_sent(&typed)
}
