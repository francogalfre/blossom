use blossom_application::acting::Prompt;

#[uniffi::export]
pub fn can_be_prompted(typed: String) -> bool {
    Prompt::typed(&typed).is_some()
}
