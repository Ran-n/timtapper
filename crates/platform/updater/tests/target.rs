/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 00:23:00.194671
+ Revised: 	2026/12/24 10:49:10.090053
*/

//! The release's targets and files: every name parses back to itself, and each file is named as the build matrix
//! names it (`timtapper-<version>-<target>…`).

use timtapper_updater::target::{Abi, Asset, Target};

#[test]
fn every_target_parses_from_its_name_and_nothing_else_does() {
    for target in Target::ALL {
        assert_eq!(Target::parse(&target.to_string()), Some(target));
    }
    let names: Vec<String> = Target::ALL.iter().map(ToString::to_string).collect();
    assert_eq!(
        names,
        [
            "windows-x86_64",
            "android-arm64-v8a",
            "android-armeabi-v7a",
            "android-x86_64",
            "android-aab",
            "web"
        ]
    );
    assert_eq!(Target::parse("linux-x86_64"), None);
}

#[test]
fn each_target_updates_from_its_own_file_and_google_plays_and_the_web_from_none() {
    assert_eq!(Target::Windows.update_asset(), Some(Asset::WindowsPortable));
    for abi in Abi::ALL {
        assert_eq!(Target::Android(abi).update_asset(), Some(Asset::AndroidApk(abi)));
    }
    assert_eq!(Target::AndroidPlay.update_asset(), None, "Google Play updates it");
    assert_eq!(Target::Web.update_asset(), None);
}

#[test]
fn every_asset_parses_from_its_key_and_is_named_with_the_version() {
    let named: Vec<(String, String)> = Asset::ALL
        .iter()
        .map(|asset| {
            assert_eq!(Asset::parse(&asset.key()), Some(*asset));
            (asset.key(), asset.file_name("1.6.0"))
        })
        .collect();
    let expected = [
        ("windows-x86_64-portable", "timtapper-1.6.0-windows-x86_64-portable.exe"),
        ("windows-x86_64-setup", "timtapper-1.6.0-windows-x86_64-setup.exe"),
        ("android-arm64-v8a", "timtapper-1.6.0-arm64-v8a.apk"),
        ("android-armeabi-v7a", "timtapper-1.6.0-armeabi-v7a.apk"),
        ("android-x86_64", "timtapper-1.6.0-x86_64.apk"),
        ("android-universal", "timtapper-1.6.0-universal.apk"),
        ("android-bundle", "timtapper-1.6.0.aab"),
        ("web", "timtapper-1.6.0-web.zip"),
    ];
    assert_eq!(named, expected.map(|(key, file)| (key.to_owned(), file.to_owned())));
    assert_eq!(Asset::parse("windows-x86_64"), None);
}

/// Runs `timtapper-asset-name` (CI's way to name each file) with `args`: its exit code and output.
fn asset_name(args: &[&str]) -> (Option<i32>, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_timtapper-asset-name"))
        .args(args)
        .output()
        .expect("ran");
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code(), text)
}

#[test]
fn ci_names_each_file_through_the_same_table() {
    use timtapper_updater::target::VERSION;
    assert_eq!(
        asset_name(&["web", "2.0.0"]),
        (Some(0), "timtapper-2.0.0-web.zip\n".into())
    );
    let (code, out) = asset_name(&["android-bundle"]);
    assert_eq!(
        (code, out.trim()),
        (Some(0), format!("timtapper-{VERSION}.aab").as_str())
    );
    for wrong in [&[][..], &["linux"], &["web", "1.0.0", "extra"]] {
        let (code, out) = asset_name(wrong);
        assert_eq!(code, Some(2), "{wrong:?}");
        assert!(
            out.contains("usage:") && out.contains("windows-x86_64-portable"),
            "{out}"
        );
    }
}
