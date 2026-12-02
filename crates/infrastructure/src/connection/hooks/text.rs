pub(super) fn line_indent(text: &str, position: usize) -> &str {
    let line_start = text[..position]
        .rfind('\n')
        .map_or(0, |newline| newline + 1);
    let line = &text[line_start..position];
    let width = line
        .bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count();
    &line[..width]
}
