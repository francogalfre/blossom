use blossom_domain::session::Terminal;

pub trait Terminals: Send + Sync {
    fn jump(&self, terminal: &Terminal);
}
