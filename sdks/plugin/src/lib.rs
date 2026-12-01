#![deny(unused, dead_code)]

#[cfg(target_family = "wasm")]
pub mod clock;
#[doc(hidden)]
pub mod export;
#[cfg(target_family = "wasm")]
pub mod files;
#[cfg(target_family = "wasm")]
pub mod network;
#[cfg(target_family = "wasm")]
pub mod settings;
pub mod text;

mod plugin;
#[cfg(target_family = "wasm")]
mod reply;

pub use blossom_protocol::logo::Logo;
pub use blossom_protocol::plugin::{
    Block, Button, CONTRACT_VERSION, Chip, Command, Contributions, CredentialKind,
    CredentialPermission, EntryKind, FilesPermission, FolderEntry, FolderPermission, Indicator,
    Link, MAXIMUM_INDICATOR_LENGTH, MAXIMUM_LINK_LENGTH, MAXIMUM_TEXT_LENGTH, Meter, Moment,
    NetworkPermission, NetworkResponse, Panel, Permissions, PluginManifest, Progress, Refusal, Row,
    Setting,
};
pub use blossom_protocol::session::StageStatus;
pub use plugin::Plugin;

#[macro_export]
macro_rules! plugin {
    ($plugin:ty) => {
        const _: () = {
            static PLUGIN: ::std::sync::LazyLock<::std::sync::Mutex<$plugin>> =
                ::std::sync::LazyLock::new(::std::default::Default::default);

            #[unsafe(no_mangle)]
            pub extern "C" fn describe() -> i32 {
                $crate::export::describe(&PLUGIN)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn indicator() -> i32 {
                $crate::export::indicator(&PLUGIN)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn command() -> i32 {
                $crate::export::command(&PLUGIN)
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn panel() -> i32 {
                $crate::export::panel(&PLUGIN)
            }
        };
    };
}
