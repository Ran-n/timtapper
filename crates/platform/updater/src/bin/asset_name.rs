/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 01:38:08.607002
+ Revised: 	2026/12/06 03:07:36.419763
*/

//! `timtapper-asset-name <asset> [version]`: the file name of a release asset (`windows-x86_64-portable`,
//! `windows-x86_64-setup`, `android-arm64-v8a`, `android-armeabi-v7a`, `android-x86_64`, `android-universal`,
//! `android-bundle`, `web`), for the workspace version unless one is given. CI names every file through it, so the
//! app and the release can't disagree.

use std::process::ExitCode;

use timtapper_updater::target::{Asset, VERSION};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let (Some(asset), 1 | 2) = (args.first().and_then(|k| Asset::parse(k)), args.len()) {
        println!("{}", asset.file_name(args.get(1).map_or(VERSION, String::as_str)));
        return ExitCode::SUCCESS;
    }
    let keys: Vec<String> = Asset::ALL.iter().map(|a| a.key()).collect();
    eprintln!("usage: timtapper-asset-name <asset> [version]");
    eprintln!("assets: {}", keys.join(", "));
    ExitCode::from(2)
}
