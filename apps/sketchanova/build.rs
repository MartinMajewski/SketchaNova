//! Gives the build label `VERSION-BUILD` to the application (spec 034).
#[path = "src/build_number.rs"]
mod build_number;

fn main() {
    // With no change in these paths, Cargo makes no new application and the number stays.
    for path in [
        "build.rs",
        "src",
        "Cargo.toml",
        "../../crates",
        "../../assets",
        "../../Cargo.toml",
        "../../Cargo.lock",
    ] {
        println!("cargo::rerun-if-changed={path}");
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
