#![deny(unused, dead_code)]

pub mod acting;
pub mod adapter;
mod answering;
pub mod attention;
pub mod catalog;
pub mod changed;
pub mod command;
pub mod configuration;
pub mod connection;
pub mod diagnostic;
pub mod event;
pub mod fresh;
#[cfg(test)]
mod grouping;
mod inbox;
pub mod intent;
pub mod jump;
pub mod keys;
pub mod limits;
pub mod mode;
pub mod notch;
pub mod outcome;
pub mod package;
#[cfg(test)]
mod pipelines;
pub mod plugin;
pub mod ports;
pub mod preferences;
pub mod project;
#[cfg(test)]
mod projects;
pub mod reducer;
#[cfg(test)]
mod renaming;
pub mod signal;
pub mod state;
#[cfg(test)]
mod turns;
pub mod updates;
pub mod worktree;
