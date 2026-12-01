use blossom_application::plugin::PluginFailure;

pub(super) const MAXIMUM_SCRIPT_SIZE: usize = 4 * 1024 * 1024;
const ALLOWED_CONTROLS: [char; 3] = ['\t', '\n', '\r'];

pub(super) fn inspect(script: &[u8]) -> Result<(), PluginFailure> {
    if script.len() > MAXIMUM_SCRIPT_SIZE {
        return Err(PluginFailure::TooLarge);
    }
    let text = std::str::from_utf8(script)
        .map_err(|_| PluginFailure::Unreadable("it is not text in UTF-8".to_owned()))?;
    if text
        .chars()
        .any(|character| character.is_control() && !ALLOWED_CONTROLS.contains(&character))
    {
        return Err(PluginFailure::Unreadable(
            "it holds a control character, which a script has no use for".to_owned(),
        ));
    }
    Ok(())
}
