#![deny(unused, dead_code)]

mod assembly;
mod building;
mod failure;
mod layout;
mod packaging;
mod record;
mod secrecy;
mod signing;
mod summary;
mod verifying;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;
use std::process::ExitCode;

use blossom_infrastructure::catalog::KEYS;

use layout::Layout;

const USAGE: &str = "usage: bun run catalog build | sign --key <private key> | verify | key --private <path outside the repository>";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let layout = Layout::of_this_repository();
    let outcome = match arguments.as_slice() {
        ["build"] => building::build(&layout).map(|index| {
            format!(
                "Built sequence {} in apps/catalog/public, unsigned. Sign it with bun run catalog sign --key <private key>.",
                index.sequence
            )
        }),
        ["sign", "--key", key] => building::build(&layout).and_then(|_| {
            signing::sign(
                &layout,
                Path::new(key),
                &KEYS,
                &mut io::stdin().lock(),
                &mut io::stdout(),
            )
            .map(|_| String::new())
        }),
        ["verify"] => verifying::verify(&layout, &KEYS).map(|sequence| {
            format!("apps/catalog/public holds sequence {sequence}, signed and whole: ready to deploy.")
        }),
        ["key", "--private", key] => secrecy::generate(Path::new(key), &layout.repository())
            .map(|public| {
                format!(
                    "The private key is in {key}. Keep it there or in a password manager, never in the repository. Its public half, for crates/infrastructure/src/catalog/keys.rs:\n{public}"
                )
            })
            .map_err(|problem| vec![problem]),
        _ => Err(vec![USAGE.to_owned()]),
    };
    match outcome {
        Ok(message) => {
            if !message.is_empty() {
                println!("{message}");
            }
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in problems {
                eprintln!("catalog: {problem}");
            }
            ExitCode::FAILURE
        }
    }
}
