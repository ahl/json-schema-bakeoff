//! `generate` end to end: the supervisor, its worker, and the status array.

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn statuses_come_back_in_order_with_a_module_for_each_ok() {
    let out = std::env::temp_dir().join(format!("json-schema-rs-0-0-supervise-{}", std::process::id()));
    let groups = serde_json::json!([
        {"key": "g0", "draft": "draft7",
         "schema": {"type": "object", "properties": {"a": {"type": "string"}}}},
        {"key": "g1", "draft": "draft3", "schema": {"type": "object"}},
        {"key": "g2", "draft": "draft2020-12", "schema": {"type": "integer"}},
    ]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_json-schema-rs-0-0"))
        .arg("generate")
        .arg(&out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(groups.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let statuses: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    let got: Vec<(&str, &str)> =
        statuses.iter().map(|s| (s["key"].as_str().unwrap(), s["status"].as_str().unwrap())).collect();
    assert_eq!(got, [("g0", "ok"), ("g1", "error"), ("g2", "error")]);
    assert!(out.join("g0.rs").exists());
    assert!(out.join("batch-deps.toml").exists());
    let _ = std::fs::remove_dir_all(&out);
}
