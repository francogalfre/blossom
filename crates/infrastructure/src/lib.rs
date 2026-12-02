#![deny(unused, dead_code)]

pub mod adapter;
pub mod catalog;
pub mod connection;
pub mod package;
pub mod plugin;
pub mod storage;
pub mod uninstallation;

mod logo;
mod stage;
#[cfg(test)]
mod temporary;
mod vetting;
