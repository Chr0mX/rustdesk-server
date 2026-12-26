use std::{fs, io::Write};

// Written here rather than by hbb_common::gen_version(): a build-dependency on
// hbb_common compiles all of it, native-tls included, for the build machine,
// which has no OpenSSL in the cross-build images.
fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    let manifest = fs::read_to_string("Cargo.toml").expect("read Cargo.toml");
    let version = manifest
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "version")
        .map(|(_, value)| value.trim())
        .expect("version in Cargo.toml");
    let build_date = chrono::Local::now().format("%Y-%m-%d %H:%M");
    let mut file = fs::File::create("./src/version.rs").expect("create version.rs");
    write!(
        file,
        "pub const VERSION: &str = {version};\n#[allow(dead_code)]\npub const BUILD_DATE: &str = \"{build_date}\";\n"
    )
    .expect("write version.rs");
}
