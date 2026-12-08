// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! End-to-end surface checks: the binary runs, reports its version,
//! and the strict/unstrict lifecycle works (root-gated cases are
//! `#[ignore]`d so the default run needs no privileges).

use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::zelynic_cmd;

/// Test that doctor works
#[test]
fn test_doctor() {
    let output = zelynic_cmd()
        .arg("doctor")
        .output()
        .expect("Failed to execute zelynic doctor");

    assert!(
        output.status.success(),
        "zelynic doctor failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "zelynic doctor produced no output");
    // NIGHT-dinner-3: the build flavor leads the report — a downloaded
    // binary answers full-life vs half-life before any host fact.
    assert!(
        stdout.contains("Build:"),
        "the doctor report must carry the Build: flavor line, got:\n{stdout}"
    );
    assert!(
        stdout.contains("FULL-LIFE") || stdout.contains("HALF-LIFE"),
        "the Build: line must name the flavor, got:\n{stdout}"
    );
}

/// NIGHT-boost-3: `--print-json` is the machine-first contract — one
/// compact single-line JSON document per invocation. doctor runs
/// unprivileged, so it pins the unified output::print_json writer
/// end-to-end: no pretty-print indentation, exactly one line, and
/// the line parses as one JSON document with the field contract
/// intact.
#[test]
fn test_doctor_print_json_is_one_compact_line() {
    let output = zelynic_cmd()
        .args(["doctor", "--print-json"])
        .output()
        .expect("Failed to execute zelynic doctor --print-json");

    assert!(
        output.status.success(),
        "zelynic doctor --print-json failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 1, "exactly one output line, got: {stdout}");
    let doc = lines[0];
    assert!(
        doc.starts_with('{') && doc.ends_with('}'),
        "a compact JSON object, got: {doc}"
    );
    assert!(
        !doc.contains("  "),
        "no pretty-print indentation, got: {doc}"
    );
    let parsed = crate::zelynic_json::Value::parse_str(doc)
        .expect("the line must parse as one JSON document");
    assert!(
        parsed.get("system").is_some() && parsed.get("ebpf_supported").is_some(),
        "field contract intact, got: {doc}"
    );
    // NIGHT-dinner-3: the flavor verdict is first-class JSON — machine
    // consumers read full-life/half-life and the lane without
    // re-encoding feature semantics.
    let flavor = parsed
        .get("build_flavor")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert!(
        flavor == "full-life" || flavor == "half-life",
        "build_flavor must name the flavor, got: {doc}"
    );
    assert!(
        parsed.get("ebpf_lane").is_some(),
        "ebpf_lane must ride the JSON contract, got: {doc}"
    );
    // night-improve-66: the BUILD block is first-class JSON — the
    // cosmostrix-diagnostics completeness (version, git_sha, variant,
    // build_time, rustc_version, profile) rides one additive object,
    // field-for-field with the human report's lines, so machine
    // consumers identify the exact artifact without re-deriving
    // anything from the version report.
    // S1: the lens is the binary's own parser — `get` on a
    // non-object is None, so an absent or malformed build block
    // trips the same panic the as_object chain produced.
    let build = parsed
        .get("build")
        .unwrap_or_else(|| panic!("the build object must ride the JSON contract, got: {doc}"));
    for key in [
        "version",
        "git_sha",
        "variant",
        "build_time",
        "rustc_version",
        "profile",
    ] {
        let value = build.get(key).and_then(|v| v.as_str()).unwrap_or_default();
        assert!(
            !value.is_empty(),
            "build.{key} must be populated (never empty), got: {doc}"
        );
    }
    // The honoring side of the NIGHT-boost-24 contract: doctor is a
    // JSON surface, so no scope note may ride stderr — the flag did
    // its job, silence is the honest answer.
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("--print-json arms the error door"),
        "a JSON surface must not warn about the flag, got: {stderr}"
    );
}

/// NIGHT-boost-24: `--print-json` on a non-JSON surface answers with
/// exactly one stderr note naming the flag's scope (the armed error
/// door + the JSON report list, the W3 wording night-focus-4) —
/// stdout and the exit code are untouched. `-V` runs unprivileged and
/// renders the version report, so this pins the honesty contract
/// end-to-end on the default path: the note fires in `main` before
/// the early return, and dispatch is never reached — one note, never
/// two.
#[test]
fn test_print_json_scope_note_rides_stderr_on_version() {
    let output = zelynic_cmd()
        .args(["--print-json", "--version"])
        .output()
        .expect("Failed to execute zelynic --print-json --version");

    assert!(
        output.status.success(),
        "the scope note must not change the exit code, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--print-json arms the error door only (JSON reports: "),
        "the note must name the scope, got: {stderr}"
    );
    assert_eq!(
        stderr
            .lines()
            .filter(|l| l.contains("--print-json arms the error door"))
            .count(),
        1,
        "exactly one scope note per invocation, got: {stderr}"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("zelynic: v"),
        "the version report itself is unchanged, got: {stdout}"
    );
}

/// Test that list-apps works (requires root + eBPF feature)
#[test]
#[ignore = "requires root + eBPF feature"]
fn test_list_apps() {
    let output = zelynic_cmd()
        .arg("list-apps")
        .output()
        .expect("Failed to execute zelynic list-apps");

    assert!(
        output.status.success(),
        "zelynic list-apps failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "zelynic list-apps produced no output");
}

/// Test that invalid rate produces error
#[test]
#[ignore = "requires root + eBPF feature"]
fn test_rate_parse() {
    let output = zelynic_cmd()
        .args(["strict", "sleep", "-d", "invalid"])
        .output()
        .expect("Failed to execute zelynic strict");

    assert!(!output.status.success(), "Invalid rate should fail");
}

/// Test strict -> unstrict cycle
#[test]
#[ignore = "requires root + eBPF feature"]
#[allow(clippy::zombie_processes)]
fn test_strict_unstrict_cycle() {
    // Start a sleep process
    let mut sleep_cmd = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("Failed to start sleep process");

    let _pid = sleep_cmd.id();

    thread::sleep(Duration::from_millis(100));

    // Apply limit (lowercase rate units; per-direction flag)
    let output = zelynic_cmd()
        .args(["strict", "sleep", "-d", "1mb"])
        .output()
        .expect("Failed to apply limit");

    assert!(
        output.status.success(),
        "Failed to apply limit: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Remove limit
    let output = zelynic_cmd()
        .args(["unstrict", "sleep"])
        .output()
        .expect("Failed to remove limit");

    assert!(
        output.status.success(),
        "Failed to remove limit: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let _ = sleep_cmd.kill();
}

/// Test version output (-V report: brand header + build facts)
#[test]
fn test_version() {
    let output = zelynic_cmd()
        .arg("--version")
        .output()
        .expect("Failed to get version");

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    // NIGHT-dinner-4 + night-signature-advanced-1: the Signature line
    // is lane-honest — "Pure eBPF builtin" on a full build, "eBPF
    // dormant" on the --no-default-features leg this suite also runs
    // under — so the pin accepts exactly the two documented variants
    // (yearless since night-ux-orion-3: the trailing year slot left
    // the masked truths, a year belongs at the front of the Copyright
    // line only) and nothing else.
    let full_life = "Signature: Pure eBPF builtin — Official Build by rezky_nightky (oxyzenQ)";
    let dormant = "Signature: eBPF dormant — Official Build by rezky_nightky (oxyzenQ)";
    let signature = stdout
        .lines()
        .find(|l| l.starts_with("Signature: "))
        .expect("Signature line present");
    assert!(
        signature == full_life || signature == dormant,
        "Signature line must be one of the two documented variants, got: {signature}"
    );
    // night-signature-advanced-1: the Depth-matrix line follows the
    // Signature line and reports the masked scheme's verdict.
    let depth = stdout
        .lines()
        .find(|l| l.contains("Depth-matrix: "))
        .expect("Depth-matrix line present");
    assert!(
        depth.contains(" status=verified ")
            && depth.contains(" anchor=b3:")
            && depth.contains(
                "layers=d0:masked-words,d1:masked-words,d2:dual-fingerprint,d3:blake3-anchor"
            )
            && depth.contains("(runtime depths; d4 rides zelynic sig)"),
        "Depth-matrix line must carry the verified shape, got: {depth}"
    );
    // night-focus-1: the d5 commit-signature state rides the same
    // line as its own field — the bare stamp word (never the
    // evidence fpr), whatever the building HEAD's signature is.
    let commit_sig = depth
        .split(" commit-sig=")
        .nth(1)
        .expect("commit-sig field present");
    assert!(
        !commit_sig.is_empty() && !commit_sig.contains(' '),
        "commit-sig carries one bare state word, got: {commit_sig}"
    );
    assert!(
        stdout.contains("zelynic: v")
            && stdout.contains("Build: ")
            && stdout.contains("License: AGPL-3.0-only OR LicenseRef-Commercial")
            && stdout.contains("Source: https://github.com/oxyzenQ-systems/zelynic"),
        "Version report must contain the full zelynic metadata, got:\n{stdout}"
    );
}
