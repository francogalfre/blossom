mod document;
mod edit;
mod template;

#[cfg(test)]
mod tests;

pub(super) use edit::{inspect, installed, removed};
pub(super) use template::Template;
