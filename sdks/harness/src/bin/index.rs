use std::process::ExitCode;

use blossom_harness::catalog;

const CHECK: &str = "--check";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let refusals: Vec<String> = match arguments.as_slice() {
        [] => {
            catalog::write();
            Vec::new()
        }
        [check] if check == CHECK => catalog::check().err().into_iter().collect(),
        packages => packages
            .iter()
            .filter_map(|package| catalog::check_one(package).err())
            .collect(),
    };
    for refusal in &refusals {
        eprintln!("{refusal}");
    }
    match refusals.is_empty() {
        true => ExitCode::SUCCESS,
        false => ExitCode::FAILURE,
    }
}
