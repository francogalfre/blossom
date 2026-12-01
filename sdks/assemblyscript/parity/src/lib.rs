#![deny(unused, dead_code)]

use std::path::Path;
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, LoadedPlugin, NetworkResponse, PluginDescription, Question, Recorded, Sent,
};

pub struct Pair {
    rust: LoadedPlugin,
    script: LoadedPlugin,
    rust_network: Arc<Recorded>,
    script_network: Arc<Recorded>,
}

impl Pair {
    pub fn start(rust: &str, script: &str, home: &Path, answers: &[(&str, u16, &str)]) -> Self {
        let rust_network = recorded(answers);
        let script_network = recorded(answers);
        let pair = Self {
            rust: LoadedPlugin::start(rust, home, Arc::clone(&rust_network)),
            script: LoadedPlugin::start(script, home, Arc::clone(&script_network)),
            rust_network,
            script_network,
        };
        let rust_description = pair.rust.description();
        let script_description = PluginDescription {
            digest: rust_description.digest.clone(),
            ..pair.script.description().clone()
        };
        assert_eq!(*rust_description, script_description);
        pair
    }

    pub fn ask(&self, question: Question, access: &Access) -> Answer {
        let rust = self.rust.ask(question.clone(), access);
        let script = self.script.ask(question.clone(), access);
        assert_eq!(rust, script, "the two answer {question:?} apart");
        assert_eq!(self.sent(), self.script_network.sent());
        rust.unwrap_or_else(|failure| panic!("{question:?} failed: {failure:?}"))
    }

    pub fn sent(&self) -> Vec<Sent> {
        self.rust_network.sent()
    }
}

fn recorded(answers: &[(&str, u16, &str)]) -> Arc<Recorded> {
    Arc::new(Recorded::new(answers.iter().map(|(url, status, body)| {
        (
            (*url).to_owned(),
            NetworkResponse {
                status: *status,
                body: (*body).to_owned(),
                headers: Default::default(),
            },
        )
    })))
}
