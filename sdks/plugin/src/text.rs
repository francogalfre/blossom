pub fn line(text: &str, maximum_length: usize) -> Option<String> {
    let kept: String = text
        .chars()
        .map(|character| match character.is_ascii_graphic() {
            true => character,
            false => ' ',
        })
        .collect();
    let line: String = kept
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(maximum_length)
        .collect();
    let line = line.trim_end();
    (!line.is_empty()).then(|| line.to_owned())
}
