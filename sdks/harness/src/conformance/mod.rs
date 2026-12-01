mod behavior;
mod breach;
mod candidates;
mod content;
mod credentials;
mod declaration;
mod decoy;
mod home;
mod hostile;
mod layout;
mod outcome;
mod reach;
mod rule;
mod scenario;
mod scope;
mod subject;
mod variation;

pub use breach::Breach;
pub use rule::Rule;

use subject::Subject;

pub fn conforms(package: &str) {
    let breaches = breaches(package);
    let listed: Vec<String> = breaches.iter().map(ToString::to_string).collect();
    assert!(
        breaches.is_empty(),
        "{package} breaks the rules every plugin keeps:\n{}",
        listed.join("\n")
    );
}

pub fn breaches(package: &str) -> Vec<Breach> {
    Subject::load(package).examine()
}
