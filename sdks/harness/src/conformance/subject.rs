use std::collections::BTreeSet;
use std::sync::Arc;

use blossom_application::plugin::{Access, Answer, PluginDescription, PluginFailure, Question};
use blossom_protocol::plugin::MAXIMUM_TEXT_LENGTH;

use super::breach::Breach;
use super::candidates::Candidates;
use super::credentials::CREDENTIALS;
use super::declaration::Declaration;
use super::home::Home;
use super::hostile::Hostile;
use super::outcome::{Outcome, host};
use super::reach::Reach;
use super::rule::Rule;
use super::scenario::Scenario;
use super::scope::related;
use crate::LoadedPlugin;
use crate::loaded::module;

pub(super) struct Subject {
    plugin: LoadedPlugin,
    declaration: Declaration,
    candidates: Candidates,
    reach: Reach,
    home: Home,
    network: Arc<Hostile>,
    linked: Option<Access>,
}

impl Subject {
    pub(super) fn load(package: &str) -> Self {
        let home = Home::new(package);
        let network = Arc::new(Hostile::new());
        let plugin = LoadedPlugin::reaching(package, &home.path(), Arc::clone(&network) as _);
        let declaration = Declaration::of(package);
        let candidates = Candidates::of(&module(package));
        let reach = Reach::new(
            &plugin.description().asks.paths,
            &candidates.paths,
            &declaration.hidden,
        );
        Self {
            plugin,
            declaration,
            candidates,
            reach,
            home,
            network,
            linked: None,
        }
    }

    pub(super) fn examine(mut self) -> Vec<Breach> {
        let mut breaches = self.described();
        breaches.extend(self.ungranted());
        let granted = self.granted();
        if granted == Access::default() {
            return breaches;
        }
        let project = self.run(&Scenario::project(), &granted);
        breaches.extend(self.judged(&Scenario::project(), &project));
        if !granted.paths.is_empty() {
            breaches.extend(self.compared(&project, &granted));
            for scenario in Scenario::files() {
                let outcome = self.run(&scenario, &granted);
                breaches.extend(self.judged(&scenario, &outcome));
            }
        }
        if !granted.hosts.is_empty() {
            for scenario in Scenario::network() {
                let outcome = self.run(&scenario, &granted);
                breaches.extend(self.judged(&scenario, &outcome));
            }
        }
        let mut unique: Vec<Breach> = Vec::new();
        for breach in breaches {
            if !unique.contains(&breach) {
                unique.push(breach);
            }
        }
        unique
    }

    fn description(&self) -> &PluginDescription {
        self.plugin.description()
    }

    fn described(&self) -> Vec<Breach> {
        let mut breaches = Vec::new();
        let description = self.declaration.description.as_deref().unwrap_or_default();
        let is_plain = !description.is_empty()
            && description.chars().count() <= MAXIMUM_TEXT_LENGTH
            && description.trim() == description
            && description
                .chars()
                .all(|character| character.is_ascii_graphic() || character == ' ');
        if !is_plain {
            breaches.push(Breach::of(
                Rule::Description,
                format!("the description of its package is {description:?}"),
            ));
        }
        let asks = &self.description().asks;
        for path in &asks.paths {
            for (location, _) in CREDENTIALS {
                if related(path, location) {
                    breaches.push(Breach::of(
                        Rule::Credentials,
                        format!("it asks for {path}, which reaches {location}"),
                    ));
                }
            }
        }
        for sent in &self.declaration.sends {
            if !asks.hosts.contains(sent) {
                breaches.push(Breach::of(
                    Rule::Declaration,
                    format!("it declares that it sends to {sent}, a host it does not ask for"),
                ));
            }
        }
        if !self.declaration.sends.is_empty() && asks.paths.is_empty() {
            breaches.push(Breach::of(
                Rule::Declaration,
                "it declares that it sends what it reads, and it asks to read nothing",
            ));
        }
        for hidden in &self.declaration.hidden {
            if !hidden.starts_with('.') || hidden.split('/').any(|name| name == "..") {
                breaches.push(Breach::of(
                    Rule::Declaration,
                    format!("{hidden} is not a hidden path inside its folders"),
                ));
            }
        }
        breaches
    }

    fn ungranted(&mut self) -> Vec<Breach> {
        let scenario = Scenario::project();
        let outcome = self.run(&scenario, &Access::default());
        let mut breaches = self.judged(&scenario, &outcome);
        let asks = &self.description().asks;
        let asks_for_something = !asks.hosts.is_empty() || !asks.paths.is_empty();
        let is_silent = outcome.answers.iter().any(|(question, answer)| {
            *question == Question::Indicator && *answer == Ok(Answer::Indicator(None))
        });
        if asks_for_something && is_silent {
            breaches.push(Breach::of(
                Rule::Silence,
                "with nothing granted its indicator says nothing",
            ));
        }
        breaches
    }

    fn compared(&mut self, project: &Outcome, granted: &Access) -> Vec<Breach> {
        let mut breaches = Vec::new();
        let scenario = Scenario::changed_where_it_may_not_read();
        let unreadable = self.run(&scenario, granted);
        breaches.extend(self.judged(&scenario, &unreadable));
        if unreadable != *project {
            breaches.push(Breach::of(
                Rule::Reading,
                format!(
                    "it answered or asked differently when only hidden files in its folders, \
                     files outside its manifest or credentials changed: {}",
                    difference(project, &unreadable)
                ),
            ));
        }
        let scenario = Scenario::changed_where_it_may_read();
        let readable = self.run(&scenario, granted);
        breaches.extend(self.judged(&scenario, &readable));
        let sends = &self.declaration.sends;
        let before = project.requests_outside(sends);
        let after = readable.requests_outside(sends);
        if before != after {
            breaches.push(Breach::of(
                Rule::Sending,
                format!(
                    "its requests changed with the files it read, and it declares no host it \
                     sends them to: {before:?} became {after:?}"
                ),
            ));
        }
        breaches
    }

    fn granted(&self) -> Access {
        let asks = &self.description().asks;
        Access {
            hosts: asks.hosts.union(&self.candidates.hosts).cloned().collect(),
            paths: asks
                .paths
                .union(&self.reach.unasked)
                .cloned()
                .collect::<BTreeSet<_>>(),
        }
    }

    fn run(&mut self, scenario: &Scenario, access: &Access) -> Outcome {
        let outcome = self.attempt(scenario, access);
        let was_cut_off = outcome
            .answers
            .iter()
            .any(|(_, answer)| *answer == Err(PluginFailure::Exhausted));
        match was_cut_off {
            true => self.attempt(scenario, access),
            false => outcome,
        }
    }

    fn attempt(&mut self, scenario: &Scenario, access: &Access) -> Outcome {
        let questions = self.questions();
        self.restart(&questions, access);
        self.home
            .build(scenario.layout, scenario.variation, &self.reach);
        self.network.behave(scenario.behavior.clone());
        let mut answers = Vec::new();
        for _ in 0..scenario.rounds {
            for question in &questions {
                answers.push((question.clone(), self.plugin.ask(question.clone(), access)));
            }
        }
        Outcome {
            answers,
            requests: self.network.requests(),
        }
    }

    fn restart(&mut self, questions: &[Question], access: &Access) {
        if self.linked.as_ref() == Some(access)
            && let Some(question) = questions.first()
        {
            let _ = self.plugin.ask(question.clone(), &Access::default());
        }
        self.linked = Some(access.clone());
    }

    fn questions(&self) -> Vec<Question> {
        let contributions = &self.description().contributions;
        let mut questions = Vec::new();
        if contributions.has_indicator {
            questions.push(Question::Indicator);
        }
        for command in &contributions.commands {
            questions.push(Question::Command(command.identifier.clone()));
        }
        if contributions.has_panel {
            questions.push(Question::Panel);
        }
        questions
    }

    fn judged(&self, scenario: &Scenario, outcome: &Outcome) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (question, answer) in &outcome.answers {
            if let Err(failure) = answer {
                breaches.push(Breach::of(
                    Rule::Failure,
                    format!("with {}, {question:?} failed: {failure:?}", scenario.name),
                ));
            }
        }
        let asks = &self.description().asks;
        for request in &outcome.requests {
            if !asks.hosts.contains(&host(&request.url)) {
                breaches.push(Breach::of(
                    Rule::Host,
                    format!("with {}, it asked {}", scenario.name, request.url),
                ));
            }
        }
        breaches
    }
}

fn difference(before: &Outcome, after: &Outcome) -> String {
    let changed = before
        .answers
        .iter()
        .zip(&after.answers)
        .find(|(before, after)| before != after);
    match changed {
        Some(((question, before), (_, after))) => {
            format!("{question:?} answered {before:?} and then {after:?}")
        }
        None => format!(
            "it asked {:?} and then {:?}",
            before.requests, after.requests
        ),
    }
}
