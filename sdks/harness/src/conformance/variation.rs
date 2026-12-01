const FIRST_PRINTABLE: u8 = b'!';
const LAST_PRINTABLE: u8 = b'~';
const PRINTABLE: u8 = LAST_PRINTABLE - FIRST_PRINTABLE + 1;
const HALF_OF_THE_PRINTABLE: u8 = PRINTABLE / 2;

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
        FIRST_PRINTABLE..=LAST_PRINTABLE => {
            FIRST_PRINTABLE + (byte - FIRST_PRINTABLE + HALF_OF_THE_PRINTABLE) % PRINTABLE
        }
        _ => byte,
    }
}
