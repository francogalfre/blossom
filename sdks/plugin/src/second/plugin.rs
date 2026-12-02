use blossom_protocol::plugin::second::{Alert, Indicator, Panel, PluginManifest};

pub trait Plugin {
    fn describe(&self) -> PluginManifest;

    fn indicator(&mut self) -> Option<Indicator> {
        None
    }

    fn command(&mut self, _command_identifier: &str) -> Option<Panel> {
        None
    }

    fn panel(&mut self) -> Option<Panel> {
        None
    }

    fn wake(&mut self) -> Option<Alert> {
        None
    }
}
