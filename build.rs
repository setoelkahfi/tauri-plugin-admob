use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

const COMMANDS: &[&str] = &[
    "trackingAuthorizationStatus",
    "requestTrackingAuthorization",
    "configure",
    "configRequest",
    "adCreate",
    "adIsLoaded",
    "adLoad",
    "adShow",
    "adHide",
    "isPrivacyOptionsRequired",
    "showPrivacyOptionsForm",
    "register_listener",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        link_google_frameworks();
    }
}

/// Google ships its iOS SDKs as static libraries. The Swift build compiles the
/// plugin against them but links nothing, so bundle them into this crate.
///
/// Each library is first merged into a single object. The app then gets the
/// Objective-C categories too, without needing `-ObjC` in its Xcode project.
fn link_google_frameworks() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap();
    let simulator = target.ends_with("-sim") || target.starts_with("x86_64");
    let platform = if simulator {
        "iphonesimulator"
    } else {
        "iphoneos"
    };
    let configuration = if env::var("DEBUG").as_deref() == Ok("true") {
        "Debug"
    } else {
        "Release"
    };
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64".to_string(),
        other => other.to_string(),
    };
    let products = out_dir
        .join("swift-rs")
        .join(env!("CARGO_PKG_NAME"))
        .join("out/Products")
        .join(format!("{configuration}-{platform}"));

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    for name in ["GoogleMobileAds", "UserMessagingPlatform"] {
        let framework = products.join(format!("{name}.framework/{name}"));
        assert!(
            framework.exists(),
            "{} is missing after the Swift build",
            framework.display()
        );
        let object = out_dir.join(format!("{name}.o"));
        let archive = out_dir.join(format!("lib{name}Merged.a"));
        run(Command::new("xcrun")
            .args(["ld", "-r", "-all_load", "-arch", &arch])
            .arg(&framework)
            .arg("-o")
            .arg(&object));
        // `ar` adds to an existing archive, so start from nothing.
        remove_if_present(&archive);
        run(Command::new("xcrun")
            .args(["ar", "crs"])
            .arg(&archive)
            .arg(&object));
        println!("cargo:rustc-link-lib=static={name}Merged");
    }
}

fn run(command: &mut Command) {
    let status = command
        .status()
        .unwrap_or_else(|error| panic!("{command:?} did not start: {error}"));
    assert!(status.success(), "{command:?} failed: {status}");
}

fn remove_if_present(path: &Path) {
    if path.exists() {
        std::fs::remove_file(path).unwrap();
    }
}
