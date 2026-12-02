use std::collections::HashSet;

const DEEPEST_NESTING: usize = 64;

#[derive(Debug)]
pub(super) struct Node {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) kind: Kind,
}

#[derive(Debug)]
pub(super) enum Kind {
    Object(Vec<Member>),
    Array(Vec<Node>),
    Text(String),
    Other,
}

#[derive(Debug)]
pub(super) struct Member {
    pub(super) key_start: usize,
    pub(super) key: String,
    pub(super) value: Node,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Malformed {
    NotJson,
    Unclear,
}

impl Node {
    pub(super) fn member(&self, key: &str) -> Option<&Member> {
        match &self.kind {
            Kind::Object(members) => members.iter().find(|member| member.key == key),
            _ => None,
        }
    }

    pub(super) fn text(&self) -> Option<&str> {
        match &self.kind {
            Kind::Text(text) => Some(text),
            _ => None,
        }
    }
}

pub(super) fn parse(text: &str) -> Result<Node, Malformed> {
    let mut reader = Reader {
        bytes: text.as_bytes(),
        text,
        position: 0,
    };
    reader.skip_whitespace();
    let root = reader.value(0)?;
    reader.skip_whitespace();
    if reader.position == reader.bytes.len() {
        Ok(root)
    } else {
        Err(Malformed::NotJson)
    }
}

struct Reader<'text> {
    bytes: &'text [u8],
    text: &'text str,
    position: usize,
}

impl Reader<'_> {
    fn value(&mut self, depth: usize) -> Result<Node, Malformed> {
        if depth > DEEPEST_NESTING {
            return Err(Malformed::Unclear);
        }
        let start = self.position;
        let kind = match self.peek() {
            Some(b'{') => Kind::Object(self.object(depth)?),
            Some(b'[') => Kind::Array(self.array(depth)?),
            Some(b'"') => Kind::Text(self.string()?),
            Some(b't') => self.word("true")?,
            Some(b'f') => self.word("false")?,
            Some(b'n') => self.word("null")?,
            Some(b'-' | b'0'..=b'9') => self.number()?,
            _ => return Err(Malformed::NotJson),
        };
        Ok(Node {
            start,
            end: self.position,
            kind,
        })
    }

    fn object(&mut self, depth: usize) -> Result<Vec<Member>, Malformed> {
        self.position += 1;
        let mut members = Vec::new();
        let mut keys = HashSet::new();
        self.skip_whitespace();
        if self.take(b'}') {
            return Ok(members);
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some(b'"') {
                return Err(Malformed::NotJson);
            }
            let key_start = self.position;
            let key = self.string()?;
            self.skip_whitespace();
            if !self.take(b':') {
                return Err(Malformed::NotJson);
            }
            self.skip_whitespace();
            let value = self.value(depth + 1)?;
            if !keys.insert(key.clone()) {
                return Err(Malformed::Unclear);
            }
            members.push(Member {
                key_start,
                key,
                value,
            });
            self.skip_whitespace();
            if self.take(b'}') {
                return Ok(members);
            }
            if !self.take(b',') {
                return Err(Malformed::NotJson);
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Vec<Node>, Malformed> {
        self.position += 1;
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.take(b']') {
            return Ok(items);
        }
        loop {
            self.skip_whitespace();
            items.push(self.value(depth + 1)?);
            self.skip_whitespace();
            if self.take(b']') {
                return Ok(items);
            }
            if !self.take(b',') {
                return Err(Malformed::NotJson);
            }
        }
    }

    fn string(&mut self) -> Result<String, Malformed> {
        self.position += 1;
        let mut decoded = String::new();
        let mut run_start = self.position;
        loop {
            match self.peek() {
                None => return Err(Malformed::NotJson),
                Some(b'"') => {
                    decoded.push_str(&self.text[run_start..self.position]);
                    self.position += 1;
                    return Ok(decoded);
                }
                Some(b'\\') => {
                    decoded.push_str(&self.text[run_start..self.position]);
                    self.position += 1;
                    self.escape(&mut decoded)?;
                    run_start = self.position;
                }
                Some(byte) if byte < 0x20 => return Err(Malformed::NotJson),
                Some(_) => self.position += 1,
            }
        }
    }

    fn escape(&mut self, decoded: &mut String) -> Result<(), Malformed> {
        let byte = self.peek().ok_or(Malformed::NotJson)?;
        self.position += 1;
        let character = match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let first = self.code_unit()?;
                let code_point = if (0xD800..0xDC00).contains(&first)
                    && self.bytes.get(self.position..self.position + 2) == Some(b"\\u")
                {
                    let resume = self.position;
                    self.position += 2;
                    let second = self.code_unit()?;
                    if (0xDC00..0xE000).contains(&second) {
                        0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                    } else {
                        self.position = resume;
                        first
                    }
                } else {
                    first
                };
                char::from_u32(code_point).unwrap_or(char::REPLACEMENT_CHARACTER)
            }
            _ => return Err(Malformed::NotJson),
        };
        decoded.push(character);
        Ok(())
    }

    fn code_unit(&mut self) -> Result<u32, Malformed> {
        let digits = self
            .text
            .get(self.position..self.position + 4)
            .filter(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .ok_or(Malformed::NotJson)?;
        self.position += 4;
        u32::from_str_radix(digits, 16).map_err(|_| Malformed::NotJson)
    }

    fn word(&mut self, word: &str) -> Result<Kind, Malformed> {
        if self.bytes[self.position..].starts_with(word.as_bytes()) {
            self.position += word.len();
            Ok(Kind::Other)
        } else {
            Err(Malformed::NotJson)
        }
    }

    fn number(&mut self) -> Result<Kind, Malformed> {
        self.take(b'-');
        if !self.take(b'0') {
            if !matches!(self.peek(), Some(b'1'..=b'9')) {
                return Err(Malformed::NotJson);
            }
            self.digits();
        }
        if self.take(b'.') && self.digits() == 0 {
            return Err(Malformed::NotJson);
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.position += 1;
            if !self.take(b'+') {
                self.take(b'-');
            }
            if self.digits() == 0 {
                return Err(Malformed::NotJson);
            }
        }
        Ok(Kind::Other)
    }

    fn digits(&mut self) -> usize {
        let start = self.position;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.position += 1;
        }
        self.position - start
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.position += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.position).copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        let is_there = self.peek() == Some(byte);
        if is_there {
            self.position += 1;
        }
        is_there
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_keeps_where_each_value_is() {
        let text = r#" { "hooks" : { "Stop": [ {"command": "a\"b"} ] }, "n": -1.5e3 } "#;
        let root = parse(text).unwrap();

        let hooks = &root.member("hooks").unwrap().value;
        let Kind::Object(events) = &hooks.kind else {
            panic!("not an object");
        };
        let Kind::Array(items) = &events[0].value.kind else {
            panic!("not an array");
        };
        assert_eq!(
            &text[items[0].start..items[0].end],
            r#"{"command": "a\"b"}"#
        );
        assert_eq!(
            items[0].member("command").unwrap().value.text(),
            Some("a\"b")
        );
        assert_eq!(&text[root.start..root.end], text.trim());
    }

    #[test]
    fn strict_json_is_all_that_is_read() {
        for text in [
            "",
            "{",
            r#"{"a": 1,}"#,
            r#"{"a": [1,]}"#,
            "// note\n{}",
            r#"{"a": 1} /* note */"#,
            r#"{a: 1}"#,
            r#"{"a": 'b'}"#,
            r#"{"a": 01}"#,
            r#"{"a": 1.}"#,
            r#"{"a": .5}"#,
            "{\"a\": \"line\nbreak\"}",
            r#"{"a": "\x"}"#,
            r#"{"a": tru}"#,
            "\u{feff}{}",
            "{} {}",
        ] {
            assert_eq!(parse(text).err(), Some(Malformed::NotJson), "{text}");
        }
    }

    #[test]
    fn a_key_given_twice_or_a_nesting_too_deep_is_not_understood() {
        assert_eq!(
            parse(r#"{"hooks": {}, "hooks": {}}"#).err(),
            Some(Malformed::Unclear)
        );
        let deep = format!("{}{}", "[".repeat(100), "]".repeat(100));
        assert_eq!(parse(&deep).err(), Some(Malformed::Unclear));
    }

    #[test]
    fn escapes_are_read_as_the_characters_they_stand_for() {
        let root = parse(r#"{"a": "é🌸\ud800\/\n"}"#).unwrap();

        assert_eq!(
            root.member("a").unwrap().value.text(),
            Some("é🌸\u{fffd}/\n")
        );
    }
}
