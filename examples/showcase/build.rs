//! Gives the program its icon in the file manager of Windows.

fn main() {
    let icon = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/icon/alovira.res");
    println!("cargo:rerun-if-changed={icon}");
    let target = |key| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo:rustc-link-arg-bins={icon}");
    }
}
