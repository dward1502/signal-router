use serde_json::Value;
use std::process::Command;

#[test]
fn route_outputs_content_gap_receipt() {
    let exe = env!("CARGO_BIN_EXE_signal-router");
    let output = Command::new(exe)
        .args(["route", "examples/repeated-question.json"])
        .output()
        .expect("run signal-router");
    assert!(output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).expect("receipt json");
    assert_eq!(json["schema_version"], "signal-router.receipt.v1");
    assert_eq!(json["decision"], "content_gap_brief");
}

#[test]
fn legal_threat_uses_full_stop_exit_code() {
    let exe = env!("CARGO_BIN_EXE_signal-router");
    let output = Command::new(exe)
        .args(["route", "examples/legal-threat.json"])
        .output()
        .expect("run signal-router");
    assert_eq!(output.status.code(), Some(3));
    let json: Value = serde_json::from_slice(&output.stdout).expect("receipt json");
    assert_eq!(json["crisis_tier"], "full_stop");
}
