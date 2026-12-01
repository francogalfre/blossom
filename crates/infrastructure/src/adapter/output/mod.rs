mod line;

pub(super) use line::OutputLine;

use std::io::{BufRead, Read};

const LONGEST_MESSAGE: usize = 1 << 20;
const LONGEST_READ: u64 = 1 << 20 | 2;

pub(super) struct AdapterOutput<Source> {
    source: Source,
    line: Vec<u8>,
}

impl<Source: BufRead> AdapterOutput<Source> {
    pub(super) fn new(source: Source) -> Self {
        Self {
            source,
            line: Vec::new(),
        }
    }

    pub(super) fn next_line(&mut self) -> OutputLine<'_> {
        self.line.clear();
        match (&mut self.source)
            .take(LONGEST_READ)
            .read_until(b'\n', &mut self.line)
        {
            Ok(0) | Err(_) => return OutputLine::Ended,
            Ok(_) => {}
        }
        let has_its_end = self.line.last() == Some(&b'\n');
        if has_its_end {
            self.line.pop();
            if self.line.last() == Some(&b'\r') {
                self.line.pop();
            }
        }
        if self.line.len() > LONGEST_MESSAGE {
            if !has_its_end && self.source.skip_until(b'\n').is_err() {
                return OutputLine::Ended;
            }
            return OutputLine::Unreadable;
        }
        match std::str::from_utf8(&self.line) {
            Ok(line) => OutputLine::Readable(line),
            Err(_) => OutputLine::Unreadable,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn a_line_is_read_without_its_end_and_the_last_one_needs_none() {
        let mut output = AdapterOutput::new(Cursor::new(b"first\nsecond\r\nlast".to_vec()));

        assert_eq!(lines(&mut output), ["first", "second", "last"]);
    }

    #[test]
    fn a_line_that_is_not_utf8_is_unreadable_and_the_next_one_is_read() {
        let mut output = AdapterOutput::new(Cursor::new(b"\xff\xfe\nnext\n".to_vec()));

        assert!(matches!(output.next_line(), OutputLine::Unreadable));
        assert!(matches!(output.next_line(), OutputLine::Readable("next")));
        assert!(matches!(output.next_line(), OutputLine::Ended));
    }

    #[test]
    fn a_line_longer_than_the_limit_is_unreadable_and_the_next_one_is_read() {
        let longest = "x".repeat(LONGEST_MESSAGE);
        let text = format!("{longest}\n{longest}\r\n{longest}y\r\n{longest}yz\nnext\n{longest}yz");
        let mut output = AdapterOutput::new(Cursor::new(text.into_bytes()));

        assert!(matches!(output.next_line(), OutputLine::Readable(line) if line == longest));
        assert!(matches!(output.next_line(), OutputLine::Readable(line) if line == longest));
        assert!(matches!(output.next_line(), OutputLine::Unreadable));
        assert!(matches!(output.next_line(), OutputLine::Unreadable));
        assert!(matches!(output.next_line(), OutputLine::Readable("next")));
        assert!(matches!(output.next_line(), OutputLine::Unreadable));
        assert!(matches!(output.next_line(), OutputLine::Ended));
    }

    #[test]
    fn a_last_line_as_long_as_the_limit_needs_no_end() {
        let longest = "x".repeat(LONGEST_MESSAGE);
        let mut output = AdapterOutput::new(Cursor::new(longest.clone().into_bytes()));

        assert!(matches!(output.next_line(), OutputLine::Readable(line) if line == longest));
        assert!(matches!(output.next_line(), OutputLine::Ended));
    }

    fn lines(output: &mut AdapterOutput<Cursor<Vec<u8>>>) -> Vec<String> {
        let mut lines = Vec::new();
        while let OutputLine::Readable(line) = output.next_line() {
            lines.push(line.to_owned());
        }
        lines
    }
}
