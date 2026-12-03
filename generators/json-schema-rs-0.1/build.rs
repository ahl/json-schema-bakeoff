//! Expose the pinned json-schema-rs version to the harness so results are
//! keyed by exactly what produced them.
//!
//! It comes out of Cargo.lock: the `version` of the `json-schema-rs`
//! package.

fn main() {
    let lock = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock.display());
    let text = std::fs::read_to_string(&lock).expect("read Cargo.lock");
    let mut version = None;
    let mut in_crate = false;
    for line in text.lines() {
        if line.starts_with("[[package]]") {
            in_crate = false;
        } else if line == "name = \"json-schema-rs\"" {
            in_crate = true;
        } else if let Some(v) = line.strip_prefix("version = \"").filter(|_| in_crate) {
            version = Some(v.trim_end_matches('"').to_string());
        }
    }
    let version = version.expect("json-schema-rs version in Cargo.lock");
    println!("cargo:rustc-env=JSR_CRATE_VERSION={version}");
}
