#![deny(unused, dead_code)]

mod core;
mod cue;
mod ear;
mod error;
mod intent;
mod mode;
mod observer;
mod preferences;
mod request;
mod signal;
mod snapshot;
mod stage;
mod tile;

uniffi::setup_scaffolding!();
