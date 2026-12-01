pub(in crate::plugin) enum Export<'answer> {
    Answering(&'answer str),
    Marking(&'answer str),
    TrappingOnceMarked(&'answer str),
    Forever,
    Trapping,
}
