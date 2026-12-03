#![deny(unused, dead_code)]

mod acting;
mod adapter;
mod catalog;
mod changed;
mod command;
mod connection;
mod core;
mod credential;
mod cue;
mod diagnostic;
mod ear;
mod error;
#[cfg(test)]
mod fixture;
mod fresh;
mod intent;
mod keys;
mod mode;
mod observer;
mod plugin;
mod preferences;
mod project;
mod request;
mod selftest;
mod signal;
mod snapshot;
mod stage;
mod step;
mod terminal;
mod tile;
mod uninstallation;
mod updates;
mod worktree;

uniffi::setup_scaffolding!();
