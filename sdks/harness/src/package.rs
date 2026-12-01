use std::path::PathBuf;

use crate::member::Member;

pub struct BunPackage {
    pub folder: PathBuf,
    pub module: PathBuf,
}

pub fn bun_package(package: &str) -> Option<BunPackage> {
    let member = Member::named(package);
    let module = member.module()?;
    Some(BunPackage {
        folder: member.folder(),
        module,
    })
}
