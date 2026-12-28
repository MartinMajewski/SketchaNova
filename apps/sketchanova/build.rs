//! Gives the build label `VERSION-BUILD` to the application (spec 034).
#[path = "src/build_number.rs"]
mod build_number;

fn main() {
    // With no change in these paths, Cargo makes no new application and the number stays.
    for path in [
        "build.rs",
        "src",
        "Cargo.toml",
        "Info.plist",
        "../../crates",
        "../../assets",
        "../../Cargo.toml",
        "../../Cargo.lock",
    ] {
        println!("cargo::rerun-if-changed={path}");
    }
    // The macOS menu bar takes the application name from this list. Without it, the bar shows the
    // file name of the executable (spec 038, FR-001).
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "macos") {
        println!(
            "cargo::rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{}/Info.plist",
            env!("CARGO_MANIFEST_DIR")
        );
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    println!(
        "cargo::rustc-env=SKETCHANOVA_BUILD={}-{}",
        env!("CARGO_PKG_VERSION"),
        build_number::from_unix(now.as_secs())
    );
}
