use blossom_application::plugin;

#[derive(uniffi::Enum)]
pub enum PluginTimer {
    Until { seconds: u64 },
    Since { seconds: u64 },
}

impl From<plugin::Timer> for PluginTimer {
    fn from(timer: plugin::Timer) -> Self {
        match timer {
            plugin::Timer::Until(seconds) => Self::Until { seconds },
            plugin::Timer::Since(seconds) => Self::Since { seconds },
        }
    }
}
