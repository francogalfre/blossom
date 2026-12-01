use std::process::ExitCode;

fn main() -> ExitCode {
    let packages: Vec<String> = std::env::args().skip(1).collect();
    if packages.is_empty() {
        eprintln!("usage: conform <package>…");
        return ExitCode::FAILURE;
    }
    let mut is_kept = true;
    for package in &packages {
        let breaches = blossom_harness::breaches(package);
        for breach in &breaches {
            eprintln!("{package} breaks the rules every plugin keeps: {breach}");
        }
        is_kept &= breaches.is_empty();
    }
    match is_kept {
        true => ExitCode::SUCCESS,
        false => ExitCode::FAILURE,
    }
}
