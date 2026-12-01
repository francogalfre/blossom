const ESCAPE: char = '\\';

pub(crate) fn value(text: &str, table: &str, key: &str) -> Option<String> {
    let mut current = "";
    for line in text.lines().map(str::trim) {
        if let Some(header) = header(line) {
            current = header;
        } else if current == table
            && let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            return quoted(value.trim());
        }
    }
    None
}

pub(crate) fn has_table(text: &str, table: &str) -> bool {
    text.lines()
        .filter_map(|line| header(line.trim()))
        .any(|header| header == table || header.starts_with(&format!("{table}.")))
}

fn header(line: &str) -> Option<&str> {
    let inside = line.strip_prefix('[')?;
    inside.split(']').next().map(str::trim)
}

fn quoted(value: &str) -> Option<String> {
    let mut characters = value.chars();
    let quote = characters
        .next()
        .filter(|quote| matches!(quote, '"' | '\''))?;
    let mut read = String::new();
    while let Some(character) = characters.next() {
        match character {
            _ if character == quote => return Some(read),
            ESCAPE if quote == '"' => read.extend(characters.next()),
            _ => read.push(character),
        }
    }
    None
}
