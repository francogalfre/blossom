pub trait Lines {
    fn shortest(&self) -> usize;
    fn line(&mut self, window: usize, line: &str);
}
