#![deny(unused, dead_code)]

#[cfg(target_family = "wasm")]
pub mod alarm;
#[doc(hidden)]
pub mod export;
#[cfg(target_family = "wasm")]
pub mod storage;

mod plugin;
#[cfg(target_family = "wasm")]
mod reply;

pub use blossom_contract::{
    Alert, Block, CONTRACT_VERSION, Indicator, Panel, Permissions, PluginManifest, TimedRow, Timer,
};
pub use blossom_plugin::{
    Button, Chip, Command, Contributions, CredentialKind, CredentialPermission, EntryKind,
    FilesPermission, FolderEntry, FolderPermission, Link, Logo, MAXIMUM_INDICATOR_LENGTH,
    MAXIMUM_LINK_LENGTH, MAXIMUM_TEXT_LENGTH, Meter, Moment, NetworkPermission, NetworkResponse,
    Progress, Refusal, Row, Setting, StageStatus, text,
};
#[cfg(target_family = "wasm")]
pub use blossom_plugin::{clock, files, network, settings};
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

            #[unsafe(no_mangle)]
            pub extern "C" fn wake() -> i32 {
                $crate::export::wake(&PLUGIN)
            }
        };
    };
}
