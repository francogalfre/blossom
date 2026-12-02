mod document;
mod edit;
mod layout;
mod template;
mod text;

#[cfg(test)]
mod tests;

pub(crate) use edit::{inspect, installed, removed};
pub(crate) use layout::{Layout, Shape};
pub(crate) use template::Template;
