use blossom_application::plugin::PluginDescription;

use super::entry::Entry;

pub struct Listed {
    pub entry: Entry,
    pub version: String,
    pub description: PluginDescription,
}
