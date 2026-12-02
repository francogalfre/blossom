use std::ops::Range;

const WHITESPACE: [char; 4] = [' ', '\t', '\r', '\n'];

pub(super) fn line_indent(text: &str, position: usize) -> &str {
    let line_start = line_start(text, position);
    let line = &text[line_start..position];
    let width = line
        .bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count();
    &line[..width]
}

pub(super) fn is_blank(text: &str) -> bool {
    text.bytes()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
}

pub(super) fn newline(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

pub(super) fn line_start(text: &str, position: usize) -> usize {
    text[..position]
        .rfind('\n')
        .map_or(0, |newline| newline + 1)
}

pub(super) fn line_end(text: &str, position: usize) -> usize {
    let end = text[position..]
        .find('\n')
        .map_or(text.len(), |newline| position + newline);
    if end > position && text.as_bytes()[end - 1] == b'\r' {
        end - 1
    } else {
        end
    }
}

pub(super) fn column(text: &str, position: usize) -> usize {
    let line = &text[line_start(text, position)..position];
    line.strip_prefix('\u{feff}')
        .unwrap_or(line)
        .chars()
        .count()
}

pub(super) fn content_end(text: &str, position: usize) -> Option<usize> {
    let content = text[..position].trim_end_matches(WHITESPACE).len();
    (content > 0).then(|| line_end(text, content))
}

pub(super) fn lines(text: &str, start: usize, end: usize) -> Range<usize> {
    let first = line_start(text, start);
    content_end(text, first).unwrap_or(0)..line_end(text, end)
}

pub(super) fn reindented(text: &str, from: usize, to: usize) -> Vec<String> {
    let indent = " ".repeat(to);
    text.lines()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                let width = line.bytes().take_while(|&byte| byte == b' ').count();
                format!("{indent}{}", &line[width.min(from)..])
            }
        })
        .collect()
}

pub(super) fn cut(text: &str, mut ranges: Vec<Range<usize>>) -> String {
    ranges.sort_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    if let Some(first) = merged.first_mut().filter(|first| first.start == 0) {
        first.end = following_content(text, first.end);
    }
    let mut kept = String::with_capacity(text.len());
    let mut position = 0;
    for range in merged {
        kept.push_str(&text[position..range.start]);
        position = range.end;
    }
    kept.push_str(&text[position..]);
    kept
}

pub(super) fn inserted(text: &str, mut insertions: Vec<(usize, String)>) -> String {
    insertions.sort_by_key(|(position, _)| *position);
    let mut written = String::with_capacity(text.len());
    let mut position = 0;
    for (at, addition) in insertions {
        written.push_str(&text[position..at]);
        written.push_str(&addition);
        position = at;
    }
    written.push_str(&text[position..]);
    written
}

pub(super) fn joined(lines: &[String], newline: &str) -> String {
    lines
        .iter()
        .map(|line| format!("{newline}{line}"))
        .collect()
}

fn following_content(text: &str, position: usize) -> usize {
    let rest = &text[position..];
    let next = position + rest.len() - rest.trim_start_matches(WHITESPACE).len();
    if next == text.len() {
        next
    } else {
        line_start(text, next)
    }
}
