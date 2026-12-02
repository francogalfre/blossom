#![deny(unused, dead_code)]

pub mod adapter;
pub mod catalog;
pub mod connection;
pub mod package;
pub mod plugin;
pub mod selftest;
pub mod storage;

mod bounded;
mod logo;
mod stage;
#[cfg(test)]
mod temporary;
mod vetting;
