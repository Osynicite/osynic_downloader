#![cfg(feature = "cli")]

use std::process::Command;

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_osynic-dl"))
}

#[test]
fn help_lists_only_wired_sources() {
    let output = binary().arg("--help").output().expect("run --help");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("SayoApi"));
    assert!(stdout.contains("OsuDirect"));
    assert!(stdout.contains("ChimuApi"));
    assert!(!stdout.contains("OsuApiV2"));
    assert!(stdout.contains("1-16"));
}

#[test]
fn version_matches_package_version() {
    let output = binary().arg("--version").output().expect("run --version");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")), "{stdout}");
}

#[test]
fn rejects_out_of_range_concurrency_with_usage_error() {
    for value in ["0", "17"] {
        let output = binary()
            .args(["-i", "123", "-c", value])
            .output()
            .expect("run with invalid concurrency");
        assert_eq!(output.status.code(), Some(2), "value {value}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("concurrency"), "{stderr}");
    }
}

#[test]
fn rejects_unwired_source_with_usage_error() {
    let output = binary()
        .args(["-i", "123", "-s", "OsuApiV2"])
        .output()
        .expect("run with unsupported source");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid source"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn rejects_invalid_single_id_without_network() {
    let output = binary()
        .args(["-i", "0", "-s", "SayoApi", "-o", "unused"])
        .output()
        .expect("run with invalid id");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Invalid beatmapset id"), "{stderr}");
}
