// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Pins for the eagle-eyes --depth handler (NIGHT-master-1): the
//! shared '/'-separated target grammar both monitor modes speak, and
//! the parse-before-execute ladder — a missing target, an empty
//! spec, and a bad focus window all surface BEFORE the root guard,
//! so the pins are deterministic on any uid (the same ladder the
//! live monitor's interval/target pins hold).
//!
//! NIGHT-private-research-3: the --focus window pins — the traffic
//! window's grammar (the shared duration parser), its 1s..30s
//! bounds, and the parse-before-root ordering.

use super::*;

/// The spec grammar: names, bare ids, and the cg: display prefix
/// round-trip — the same tokens the live monitor parses, extracted
/// here so the two modes can never drift apart.
#[test]
fn spec_parse_accepts_names_ids_and_cg_prefix() {
    let tokens = parse_target_spec("brave/cg:123/456").expect("the mixed spec parses");
    assert_eq!(tokens.len(), 3, "three tokens from three segments");
    match &tokens[0] {
        Target::ProcessName(name) => assert_eq!(name, "brave"),
        other => panic!("a non-numeric token is a process name, got {other:?}"),
    }
    assert!(matches!(tokens[1], Target::CgroupId(123)));
    assert!(matches!(tokens[2], Target::CgroupId(456)));
    // NIGHT-dinner-16: the trim contract now REFUSES hollow specs.
    // Whitespace around a slash is legal (trim), an empty segment is
    // the usage error — the blade-18 colon contract mirrored onto the
    // slash grammar: `brave//firefox` used to filter the hollow middle
    // away and silently drop whatever the user meant by the third
    // token.
    let trimmed = parse_target_spec(" brave / firefox ").expect("trim parses");
    assert_eq!(trimmed.len(), 2);
    for empty in ["/", " // "] {
        let err = parse_target_spec(empty).expect_err("an empty spec must fail");
        assert!(
            format!("{err}").contains("No targets in"),
            "the error must name the spec, got: {err}"
        );
    }
    for hollow in ["brave//firefox", "brave/", "/brave", " brave /  / firefox"] {
        let err = parse_target_spec(hollow).expect_err("a hollow spec must fail");
        assert!(
            format!("{err}").contains("empty target in"),
            "the error must name the empty segment, got: {err}"
        );
    }
}

/// NIGHT-master-1: --depth with no target is the actionable usage
/// error, BEFORE the privilege guard — the owner's muscle-memory
/// invocation (`zelynic ee --depth`) teaches the target it needs.
#[test]
fn depth_without_target_surfaces_before_root_guard() {
    let err = handle_eagle_eyes_depth(None, None, false).expect_err("no target must fail");
    let msg = format!("{err}");
    assert!(
        msg.contains("--depth needs a TARGET"),
        "the error must teach the missing target, got: {msg}"
    );
    assert!(
        msg.contains("zelynic ee 12345 --depth"),
        "the tip must carry a runnable example, got: {msg}"
    );
    assert!(
        !msg.contains("root required"),
        "the usage error must precede the root guard, got: {msg}"
    );
}

/// An empty spec under --depth fails on the shared grammar's error,
/// also before the root guard (the live monitor's own pin shape).
#[test]
fn empty_spec_under_depth_surfaces_before_root_guard() {
    let err = handle_eagle_eyes_depth(Some("/"), None, false).expect_err("empty spec must fail");
    let msg = format!("{err}");
    assert!(msg.contains("No targets in"), "got: {msg}");
    assert!(
        !msg.contains("root required"),
        "the spec error must precede the root guard, got: {msg}"
    );
}

/// NIGHT-private-research-3: a typo'd focus window surfaces the
/// duration grammar's error with its did-you-mean tip, BEFORE the
/// root guard — the same fail-fast ladder every flag validation owns
/// (safe on any uid: the parse returns before any observer work).
#[test]
fn focus_window_typo_surfaces_before_root_guard() {
    let err = handle_eagle_eyes_depth(Some("brave"), Some("3min"), false)
        .expect_err("a typo'd focus window must fail");
    let msg = format!("{err}");
    assert!(
        msg.contains("Invalid duration '3min'"),
        "the duration error must lead (the shared grammar), got: {msg}"
    );
    assert!(
        msg.contains("tip: a similar value exists: '3m'"),
        "the duration typo tip rides along, got: {msg}"
    );
    assert!(
        !msg.contains("root required"),
        "the focus error must precede the root guard, got: {msg}"
    );
}

/// NIGHT-private-research-3: the focus window's 1s..30s bounds —
/// the same bounds-spelled-out error shape the monitor interval
/// owns, surfaced before the privilege ask.
#[test]
fn focus_window_bounds_surface_before_root_guard() {
    for bad in ["0", "31", "60s", "1m"] {
        let err = handle_eagle_eyes_depth(Some("brave"), Some(bad), false)
            .expect_err("an out-of-bounds focus window must fail");
        let msg = format!("{err}");
        assert!(
            msg.contains("must be between 1s and 30s"),
            "focus '{bad}' must name the bounds, got: {msg}"
        );
        assert!(
            !msg.contains("root required"),
            "the bounds error must precede the root guard, got: {msg}"
        );
    }
    // The legal edge values parse (and then fail on the root guard —
    // the proof the bounds check PASSED for them).
    for good in ["1", "1s", "30", "30s"] {
        let err = handle_eagle_eyes_depth(Some("brave"), Some(good), false)
            .expect_err("an in-bounds window proceeds to the root guard");
        let msg = format!("{err}");
        assert!(
            msg.contains("root required"),
            "focus '{good}' parses — the ladder reached the root guard, got: {msg}"
        );
    }
}

// ── NIGHT-dinner-18: the launch-time liveness gate pins ───────────
//
// resolve_live_targets owns the semantics both eagle-eyes modes lean
// on at the door (the verifier-lineage mandate: a target that names
// nothing is refused, never soft-entered). The pins seed an identity
// map through the cfg(test) insert seam — rootless, deterministic,
// no /proc dependency.

use crate::ebpf::identity::ProcessIdentity;

fn identity_with(comms: &[(&str, u32)]) -> IdentityMap {
    let mut identity = IdentityMap::new();
    for (comm, cg) in comms {
        identity.insert(ProcessIdentity {
            cgroup_id: *cg,
            uid: 1000,
            comm: (*comm).to_string(),
        });
    }
    identity
}

/// The liveness verdict per token shape: a live id passes, a dead id
/// misses with its display label, a live name matches
/// case-insensitively, a typo'd name misses — and a cgroup whose comm
/// reads empty is ALIVE (the identity walk's crash-recovery contract:
/// the entry exists for every cgroup carrying a live process, so the
/// gate never refuses a live cgroup for an unreadable name).
#[test]
fn liveness_gate_verdicts_per_token_shape() {
    let identity = identity_with(&[("brave", 7001), ("firefox", 7003)]);
    let mut with_empty_comm = identity_with(&[]);
    with_empty_comm.insert(ProcessIdentity {
        cgroup_id: 18526,
        uid: 1000,
        comm: String::new(),
    });

    // A live id passes.
    let (ids, misses) = resolve_live_targets(&[Target::CgroupId(7001)], &identity);
    assert_eq!(ids, vec![7001]);
    assert!(
        misses.is_empty(),
        "a live id is not a miss, got: {misses:?}"
    );

    // A dead id misses with its display label — the fabricated empty
    // report shape is refused, the strict family's no-match verdict.
    let (ids, misses) = resolve_live_targets(&[Target::CgroupId(99999)], &identity);
    assert!(ids.is_empty());
    assert_eq!(misses, vec!["cg:99999".to_string()]);

    // A live name matches case-insensitively.
    let (ids, misses) = resolve_live_targets(&[Target::ProcessName("BRAVE".into())], &identity);
    assert_eq!(ids, vec![7001]);
    assert!(misses.is_empty());

    // A typo'd name misses by name.
    let (ids, misses) = resolve_live_targets(&[Target::ProcessName("brav".into())], &identity);
    assert!(ids.is_empty());
    assert_eq!(misses, vec!["brav".to_string()]);

    // An empty-comm cgroup is ALIVE (crash-recovery contract).
    let (ids, _) = resolve_live_targets(&[Target::CgroupId(18526)], &with_empty_comm);
    assert_eq!(ids, vec![18526]);
}

/// A mixed spec reports the partial miss alongside the hit — the
/// launch gate's all-miss refusal never fires on a spec with at
/// least one live target (the depth report renders the misses; the
/// live frame notes them in place).
#[test]
fn liveness_gate_reports_partial_misses_alongside_hits() {
    let identity = identity_with(&[("brave", 7001), ("firefox", 7003)]);
    let (ids, misses) = resolve_live_targets(
        &[
            Target::parse("brave"),
            Target::parse("cg:99999"),
            Target::parse("chromium"),
        ],
        &identity,
    );
    assert_eq!(ids, vec![7001]);
    assert_eq!(
        misses,
        vec!["cg:99999".to_string(), "chromium".to_string()],
        "the dead id and the typo'd name both carry their display label"
    );
}

/// The duplicate-token contract (the render twin's false-miss, fixed
/// in the same pass): a repeated name token stays a hit on every
/// copy — the launch gate counts misses per token, so a false miss
/// on the second copy would inflate the miss count toward the
/// all-miss refusal.
#[test]
fn liveness_gate_duplicate_token_is_not_a_false_miss() {
    let identity = identity_with(&[("brave", 7001)]);
    let (ids, misses) =
        resolve_live_targets(&[Target::parse("brave"), Target::parse("brave")], &identity);
    assert_eq!(ids, vec![7001]);
    assert!(misses.is_empty(), "got: {misses:?}");
}

/// The reaudit find: '::' is the strict-family list separator — a
/// spec carrying it used to walk as ONE name ('brave::electron'),
/// miss the identity walk, and report "No live cgroup matches" (a
/// dead-app verdict for a grammar mistake). The grammar tip now
/// fires ahead of the hollow- and empty-segment checks (the
/// separator is the root cause) and names the '/' fix.
#[test]
fn spec_parse_refuses_the_strict_list_separator() {
    for spec in [
        "brave::electron",
        "brave::",
        "::electron",
        " brave :: firefox ",
    ] {
        let err = parse_target_spec(spec).expect_err("a '::' spec must fail with the grammar tip");
        let shown = format!("{err}");
        assert!(
            shown.contains("'/'-separated"),
            "the grammar tip must name the '/' grammar for {spec:?}, got: {shown}"
        );
        // The JSON door's split marker (chain_parts): the tip rides
        // the embedded `  tip: ` line, so a --print-json consumer
        // gets a real tip field — never the empty-tip class the
        // transcript flagged.
        assert!(
            shown.contains("\n  tip: "),
            "the tip must ride the embedded marker for the JSON door, got: {shown}"
        );
        assert!(
            shown.contains(spec.trim()),
            "the error must echo the spec, got: {shown}"
        );
    }
    // The '/' grammar itself is untouched.
    assert!(parse_target_spec("brave/electron").is_ok());
    assert!(parse_target_spec("brave/cg:123/456").is_ok());
}
