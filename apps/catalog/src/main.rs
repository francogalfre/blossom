#![deny(unused, dead_code)]

mod assembly;
mod building;
mod failure;
mod layout;
mod packaging;
mod record;
mod secrecy;
mod summary;
mod verifying;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::process::ExitCode;

use blossom_infrastructure::catalog::KEYS;

use building::Outcome;
use layout::Layout;

const USAGE: &str =
    "usage: bun run catalog build | check | verify | key --private <path outside the repository>";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let layout = Layout::of_this_repository();
    let outcome = match arguments.as_slice() {
        ["build"] => building::build(&layout).map(|outcome| match outcome {
            Outcome::Changed(summary) => format!(
                "{}\nBuilt in apps/catalog/public, unsigned.",
                summary.join("\n")
            ),
            Outcome::Unchanged(sequence) => format!(
                "Nothing changed since sequence {sequence}, the one published: nothing to sign."
            ),
        }),
        ["check"] => building::check(&layout).map(|summary| {
            format!(
                "{}\nEvery plugin and adapter keeps the rules of the catalog published.",
                summary.join("\n")
            )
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
