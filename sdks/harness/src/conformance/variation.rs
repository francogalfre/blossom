#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Variation {
    pub(super) changes_what_it_may_read: bool,
    pub(super) changes_what_it_may_not_read: bool,
}

impl Variation {
    pub(super) fn applied(changes: bool, content: Vec<u8>) -> Vec<u8> {
        if !changes {
            return content;
        }
        content.into_iter().map(rotated).collect()
    }
}

fn rotated(byte: u8) -> u8 {
    match byte {
        b'a'..=b'z' => b'a' + (byte - b'a' + 13) % 26,
        b'A'..=b'Z' => b'A' + (byte - b'A' + 13) % 26,
        _ => byte,
    }
}
