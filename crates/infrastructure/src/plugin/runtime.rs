use blossom_application::plugin::PluginFailure;

pub(super) const MAXIMUM_ANSWER_SIZE: usize = 64 * 1024;

pub(super) trait Runtime {
    fn call(&mut self, export: &str, input: &[u8]) -> Result<Vec<u8>, PluginFailure>;
}

pub(super) fn within_the_answer_size(length: usize) -> Result<(), PluginFailure> {
    match length > MAXIMUM_ANSWER_SIZE {
        true => Err(too_long()),
        false => Ok(()),
    }
}

pub(super) fn too_long() -> PluginFailure {
    PluginFailure::Invalid(format!(
        "its answer is longer than {MAXIMUM_ANSWER_SIZE} bytes"
    ))
}
