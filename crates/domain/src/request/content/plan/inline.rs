use std::ops::Range;

use super::{Span, SpanStyle};

pub fn spans_of(text: &str) -> Vec<Span> {
    let characters: Vec<char> = text.chars().collect();
    let mut spans: Vec<Span> = Vec::new();
    read(&characters, SpanStyle::default(), &mut spans);
    spans
}

fn read(characters: &[char], style: SpanStyle, spans: &mut Vec<Span>) {
    let mut text = String::new();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        let next = characters.get(index + 1).copied();
        match character {
            '\\' if next.is_some_and(|next| next.is_ascii_punctuation()) => {
                text.extend(next);
                index += 2;
            }
            '`' => {
                let run = run_of(characters, index);
                match closing_code(characters, index + run, run) {
                    Some(end) => {
                        flush(spans, &mut text, style);
                        let code = SpanStyle {
                            is_code: true,
                            ..style
                        };
                        append(spans, code_text(&characters[index + run..end]), code);
                        index = end + run;
                    }
                    None => {
                        text.extend(&characters[index..index + run]);
                        index += run;
                    }
                }
            }
            '!' | '[' => {
                let bracket = if character == '!' { index + 1 } else { index };
                match link_at(characters, bracket) {
                    Some((label, end)) => {
                        flush(spans, &mut text, style);
                        let linked = SpanStyle {
                            is_link: character == '[',
                            ..style
                        };
                        read(&characters[label], linked, spans);
                        index = end;
                    }
                    None => {
                        text.push(character);
                        index += 1;
                    }
                }
            }
            '<' => match autolink_at(characters, index) {
                Some(end) => {
                    flush(spans, &mut text, style);
                    let address: String = characters[index + 1..end].iter().collect();
                    let linked = SpanStyle {
                        is_link: true,
                        ..style
                    };
                    append(spans, address, linked);
                    index = end + 1;
                }
                None => {
                    text.push(character);
                    index += 1;
                }
            },
            '*' | '_' | '~' => {
                let run = run_of(characters, index);
                match delimited(characters, index, run) {
                    Some((length, close)) => {
                        flush(spans, &mut text, style);
                        let inner = emphasized(style, character, length);
                        read(&characters[index + length..close], inner, spans);
                        index = close + length;
                    }
                    None => {
                        text.extend(&characters[index..index + run]);
                        index += run;
                    }
                }
            }
            _ => {
                text.push(character);
                index += 1;
            }
        }
    }
    flush(spans, &mut text, style);
}

fn flush(spans: &mut Vec<Span>, text: &mut String, style: SpanStyle) {
    if !text.is_empty() {
        append(spans, std::mem::take(text), style);
    }
}

fn append(spans: &mut Vec<Span>, text: String, style: SpanStyle) {
    match spans.last_mut() {
        Some(last) if last.style == style => last.text.push_str(&text),
        _ => spans.push(Span { text, style }),
    }
}

fn emphasized(style: SpanStyle, character: char, length: usize) -> SpanStyle {
    match (character, length) {
        ('~', _) => SpanStyle {
            is_struck: true,
            ..style
        },
        (_, 1) => SpanStyle {
            is_emphasis: true,
            ..style
        },
        _ => SpanStyle {
            is_strong: true,
            ..style
        },
    }
}

fn run_of(characters: &[char], index: usize) -> usize {
    characters[index..]
        .iter()
        .take_while(|character| **character == characters[index])
        .count()
}

fn closing_code(characters: &[char], from: usize, run: usize) -> Option<usize> {
    let mut index = from;
    while index < characters.len() {
        if characters[index] == '`' {
            let closing = run_of(characters, index);
            if closing == run {
                return Some(index);
            }
            index += closing;
        } else {
            index += 1;
        }
    }
    None
}

fn code_text(characters: &[char]) -> String {
    let text: String = characters.iter().collect();
    let is_padded = text.len() > 2 && text.starts_with(' ') && text.ends_with(' ');
    if is_padded && !text.trim().is_empty() {
        text[1..text.len() - 1].to_owned()
    } else {
        text
    }
}

fn delimited(characters: &[char], index: usize, run: usize) -> Option<(usize, usize)> {
    let character = characters[index];
    let follows_a_word = index > 0 && characters[index - 1].is_alphanumeric();
    let opens = characters
        .get(index + run)
        .is_some_and(|next| !next.is_whitespace());
    if !opens || (character == '_' && follows_a_word) {
        return None;
    }
    let lengths: &[usize] = match (character, run) {
        ('~', 1) => &[],
        ('~', _) => &[2],
        (_, 1) => &[1],
        _ => &[2, 1],
    };
    lengths.iter().find_map(|length| {
        closer(characters, index + length, *length).map(|close| (*length, close))
    })
}

fn closer(characters: &[char], from: usize, length: usize) -> Option<usize> {
    let character = characters[from - 1];
    let mut index = from;
    while index < characters.len() {
        match characters[index] {
            '\\' => index += 2,
            '`' => {
                let run = run_of(characters, index);
                index =
                    closing_code(characters, index + run, run).map_or(index + run, |end| end + run);
            }
            found if found == character => {
                let run = run_of(characters, index);
                let fits = run == length || run >= 3;
                let follows_text = index > from && !characters[index - 1].is_whitespace();
                let ends_a_word = character != '_'
                    || !characters
                        .get(index + run)
                        .is_some_and(|after| after.is_alphanumeric());
                if fits && follows_text && ends_a_word {
                    return Some(index + run - length);
                }
                index += run;
            }
            _ => index += 1,
        }
    }
    None
}

fn link_at(characters: &[char], open: usize) -> Option<(Range<usize>, usize)> {
    if characters.get(open) != Some(&'[') {
        return None;
    }
    let close = matching(characters, open, '[', ']')?;
    if characters.get(close + 1) != Some(&'(') {
        return None;
    }
    let end = matching(characters, close + 1, '(', ')')?;
    Some((open + 1..close, end + 1))
}

fn matching(characters: &[char], open: usize, opening: char, closing: char) -> Option<usize> {
    let mut depth = 0;
    let mut index = open;
    while index < characters.len() {
        match characters[index] {
            '\\' => index += 1,
            found if found == opening => depth += 1,
            found if found == closing => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn autolink_at(characters: &[char], open: usize) -> Option<usize> {
    let length = characters[open + 1..].iter().position(|character| {
        *character == '>' || character.is_whitespace() || *character == '<'
    })?;
    let end = open + 1 + length;
    let inner = &characters[open + 1..end];
    let is_address = characters[end] == '>'
        && !inner.is_empty()
        && inner
            .iter()
            .any(|character| *character == ':' || *character == '@');
    is_address.then_some(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_one_span() {
        assert_eq!(spans_of("Split the reducer"), [plain("Split the reducer")]);
    }

    #[test]
    fn strong_emphasis_code_and_struck_text_are_styled() {
        assert_eq!(
            spans_of("Split **advance** by *kind*, run `cargo test` and ~~skip~~ nothing"),
            [
                plain("Split "),
                styled("advance", strong()),
                plain(" by "),
                styled("kind", emphasis()),
                plain(", run "),
                styled("cargo test", code()),
                plain(" and "),
                styled(
                    "skip",
                    SpanStyle {
                        is_struck: true,
                        ..SpanStyle::default()
                    }
                ),
                plain(" nothing"),
            ]
        );
    }

    #[test]
    fn three_stars_are_strong_and_emphasized() {
        assert_eq!(
            spans_of("***both***"),
            [styled(
                "both",
                SpanStyle {
                    is_emphasis: true,
                    ..strong()
                }
            )]
        );
    }

    #[test]
    fn a_link_keeps_its_label_and_an_image_its_alternative_text() {
        assert_eq!(
            spans_of("See [the docs](https://example.com) and ![a chart](chart.png)"),
            [
                plain("See "),
                styled("the docs", link()),
                plain(" and a chart"),
            ]
        );
        assert_eq!(
            spans_of("<https://example.com>"),
            [styled("https://example.com", link())]
        );
    }

    #[test]
    fn delimiters_without_a_partner_and_escapes_stay_as_they_are() {
        assert_eq!(spans_of("2 * 3 = 6"), [plain("2 * 3 = 6")]);
        assert_eq!(spans_of("snake_case_name"), [plain("snake_case_name")]);
        assert_eq!(spans_of(r"\*not emphasis\*"), [plain("*not emphasis*")]);
        assert_eq!(spans_of("`unclosed"), [plain("`unclosed")]);
        assert_eq!(spans_of("[label] (x)"), [plain("[label] (x)")]);
        assert_eq!(spans_of(r"\u{202e}"), [plain(r"\u{202e}")]);
    }

    #[test]
    fn delimiters_inside_code_are_code() {
        assert_eq!(
            spans_of("*a `b*` c*"),
            [
                styled("a ", emphasis()),
                styled(
                    "b*",
                    SpanStyle {
                        is_emphasis: true,
                        ..code()
                    }
                ),
                styled(" c", emphasis()),
            ]
        );
    }

    fn plain(text: &str) -> Span {
        styled(text, SpanStyle::default())
    }

    fn styled(text: &str, style: SpanStyle) -> Span {
        Span {
            text: text.to_owned(),
            style,
        }
    }

    fn strong() -> SpanStyle {
        SpanStyle {
            is_strong: true,
            ..SpanStyle::default()
        }
    }

    fn emphasis() -> SpanStyle {
        SpanStyle {
            is_emphasis: true,
            ..SpanStyle::default()
        }
    }

    fn code() -> SpanStyle {
        SpanStyle {
            is_code: true,
            ..SpanStyle::default()
        }
    }

    fn link() -> SpanStyle {
        SpanStyle {
            is_link: true,
            ..SpanStyle::default()
        }
    }
}
