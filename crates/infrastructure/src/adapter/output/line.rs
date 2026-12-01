pub(in crate::adapter) enum OutputLine<'output> {
    Readable(&'output str),
    Unreadable,
    Ended,
}
