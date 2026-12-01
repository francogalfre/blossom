use std::process::ExitCode;

use blossom_harness::catalog;

fn main() -> ExitCode {
    let packages: Vec<String> = std::env::args().skip(1).collect();
    if packages.is_empty() {
        catalog::write();
        return ExitCode::SUCCESS;
    }
    let refusals: Vec<String> = packages
        .iter()
        .filter_map(|package| catalog::check(package).err())
        .collect();
    for refusal in &refusals {
        eprintln!("{refusal}");
    }
    match refusals.is_empty() {
        true => ExitCode::SUCCESS,
        false => ExitCode::FAILURE,
    }
}
