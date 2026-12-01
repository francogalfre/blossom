const MAXIMUM_MAGNITUDE: f64 = 1_000_000.0;
const MINIMUM_RADIUS: f64 = 0.000_001;

#[derive(Clone, Copy)]
enum Argument {
    Number,
    Radius,
    Flag,
}

const COORDINATE: [Argument; 1] = [Argument::Number];
const POINT: [Argument; 2] = [Argument::Number; 2];
const TWO_POINTS: [Argument; 4] = [Argument::Number; 4];
const THREE_POINTS: [Argument; 6] = [Argument::Number; 6];
const ARC: [Argument; 7] = [
    Argument::Radius,
    Argument::Radius,
    Argument::Number,
    Argument::Flag,
    Argument::Flag,
    Argument::Number,
    Argument::Number,
];

pub(super) fn is_path_data(text: &str) -> bool {
    let mut reader = Reader {
        bytes: text.as_bytes(),
        position: 0,
    };
    let Some(mut command) = reader.command() else {
        return false;
    };
    if !command.eq_ignore_ascii_case(&b'm') {
        return false;
    }
    loop {
        if !reader.arguments(command) {
            return false;
        }
        if reader.repeats() {
            if command.eq_ignore_ascii_case(&b'z') {
                return false;
            }
        } else if reader.is_at_end() {
            return true;
        } else if let Some(next) = reader.command() {
            command = next;
        } else {
            return false;
        }
    }
}

struct Reader<'text> {
    bytes: &'text [u8],
    position: usize,
}

impl Reader<'_> {
    fn is_at_end(&mut self) -> bool {
        self.skip_whitespace();
        self.position == self.bytes.len()
    }

    fn repeats(&mut self) -> bool {
        let start = self.position;
        self.skip_separator();
        let starts_a_number = self
            .peek()
            .is_some_and(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-' | b'+'));
        if !starts_a_number {
            self.position = start;
        }
        starts_a_number
    }

    fn command(&mut self) -> Option<u8> {
        self.skip_whitespace();
        let byte = self
            .peek()
            .filter(|byte| b"MmZzLlHhVvCcSsQqTtAa".contains(byte))?;
        self.position += 1;
        Some(byte)
    }

    fn arguments(&mut self, command: u8) -> bool {
        let arguments: &[Argument] = match command.to_ascii_lowercase() {
            b'z' => &[],
            b'h' | b'v' => &COORDINATE,
            b'm' | b'l' | b't' => &POINT,
            b's' | b'q' => &TWO_POINTS,
            b'c' => &THREE_POINTS,
            _ => &ARC,
        };
        arguments.iter().enumerate().all(|(index, argument)| {
            if index == 0 {
                self.skip_whitespace();
            } else {
                self.skip_separator();
            }
            match argument {
                Argument::Number => self.number(0.0),
                Argument::Radius => self.number(MINIMUM_RADIUS),
                Argument::Flag => self.flag(),
            }
        })
    }

    fn flag(&mut self) -> bool {
        let is_flag = self.peek().is_some_and(|byte| matches!(byte, b'0' | b'1'));
        if is_flag {
            self.position += 1;
        }
        is_flag
    }

    fn number(&mut self, minimum_magnitude: f64) -> bool {
        let start = self.position;
        if self.peek().is_some_and(|byte| matches!(byte, b'-' | b'+')) {
            self.position += 1;
        }
        let mut digit_count = self.skip_digits();
        if self.peek() == Some(b'.') {
            self.position += 1;
            digit_count += self.skip_digits();
        }
        if digit_count == 0 {
            return false;
        }
        self.skip_exponent();
        std::str::from_utf8(&self.bytes[start..self.position])
            .ok()
            .and_then(|number| number.parse::<f64>().ok())
            .is_some_and(|value| {
                let magnitude = value.abs();
                magnitude == 0.0 || (minimum_magnitude..=MAXIMUM_MAGNITUDE).contains(&magnitude)
            })
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.position).copied()
    }

    fn skip_separator(&mut self) {
        self.skip_whitespace();
        if self.peek() == Some(b',') {
            self.position += 1;
            self.skip_whitespace();
        }
    }

    fn skip_whitespace(&mut self) {
        while self
            .peek()
            .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0C))
        {
            self.position += 1;
        }
    }

    fn skip_digits(&mut self) -> usize {
        let start = self.position;
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.position += 1;
        }
        self.position - start
    }

    fn skip_exponent(&mut self) {
        let start = self.position;
        if !self.peek().is_some_and(|byte| matches!(byte, b'e' | b'E')) {
            return;
        }
        self.position += 1;
        if self.peek().is_some_and(|byte| matches!(byte, b'-' | b'+')) {
            self.position += 1;
        }
        if self.skip_digits() == 0 {
            self.position = start;
        }
    }
}
