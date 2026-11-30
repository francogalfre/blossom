#![deny(unused, dead_code)]

mod core;
mod ear;
mod error;
mod intent;
mod observer;

uniffi::setup_scaffolding!();
