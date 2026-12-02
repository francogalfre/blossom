#![deny(unused, dead_code)]

mod assembly;
mod building;
mod failure;
mod history;
mod keeping;
mod layout;
mod packaging;
mod record;
mod secrecy;
mod site;
mod summary;
mod verifying;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod server;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::process::ExitCode;

use blossom_infrastructure::catalog::KEYS;

use building::Outcome;
use layout::Layout;
use site::Site;

const USAGE: &str =
    "usage: bun run catalog build | check | verify | key --private <path outside the repository>";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let layout = Layout::of_this_repository();
    let site = || Site::of_this_repository().map_err(|problem| vec![problem]);
    let outcome = match arguments.as_slice() {
        ["build"] => site().and_then(|site| building::build(&layout, &site)).map(|outcome| match outcome {
            Outcome::Changed(summary) => format!(
                "{}\nBuilt in apps/catalog/public, unsigned.",
                summary.join("\n")
            ),
            Outcome::Unchanged(sequence) => format!(
                "Nothing changed since sequence {sequence}, the one published: nothing to sign."
            ),
        }),
        ["check"] => site()
            .and_then(|site| building::check(&layout, &site))
            .map(|summary| {
                format!(
                    "{}\nEvery plugin and adapter keeps the rules of the catalog published.",
                    summary.join("\n")
                )
            }),
        ["verify"] => site()
            .and_then(|site| verifying::verify(&layout, &site, &KEYS))
            .map(|sequence| {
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
