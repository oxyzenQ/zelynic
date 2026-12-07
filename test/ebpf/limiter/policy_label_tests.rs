// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Unit pins for the policy-name ledger's pure core (night-focus-4,
//! W4 — kept in the repo's single test/ tree, cosmostrix Pattern C,
//! #[path]-wired from policy_label.rs). The map I/O itself is root
//! lane only (the battery's R-lane owns it end to end); these pins
//! hold the byte law, the merge law, and the degrade law the surfaces
//! ride: the word wins when a row carries one, the walk label keeps
//! its census duty otherwise, and the ghost-row marker survives both.

use std::collections::HashSet;

use super::{census_label, census_label_full, raw_to_word, word_to_raw};
use crate::ebpf::identity::{IdentityMap, ProcessIdentity};

// ── the byte codec ─────────────────────────────────────────────

#[test]
fn word_round_trips_through_the_fixed_row() {
    let raw = word_to_raw("sleep");
    assert_eq!(raw_to_word(&raw), "sleep");
}

/// A word past the 64-byte cap truncates — display sugar never
/// grows past its own row.
#[test]
fn word_past_the_cap_truncates() {
    let long = "a".repeat(100);
    let raw = word_to_raw(&long);
    assert_eq!(raw_to_word(&raw), "a".repeat(64));
}

/// The padding law: bytes past the word read as zeros, so a decode
/// stops at the first zero (the raw is a fixed-width row, not a C
/// string — but the decode law is the same shape).
#[test]
fn padding_decodes_as_the_word_end() {
    let mut raw = [0u8; 64];
    raw[..5].copy_from_slice(b"brave");
    assert_eq!(raw_to_word(&raw), "brave");
    assert!(raw[5..].iter().all(|&b| b == 0));
}

/// An empty word encodes to the all-zero row (and write_rows refuses
/// it before the map ever sees it — the guard is the fn's own).
#[test]
fn empty_word_encodes_to_zeros() {
    let raw = word_to_raw("");
    assert!(raw.iter().all(|&b| b == 0));
    assert_eq!(raw_to_word(&raw), "");
}

// ── the merge law (the status table's census_label) ────────────

/// The typed word wins over the walk's census pick when a live member
/// exists — the exact R11/R12 drift the ledger closes.
#[test]
fn census_label_word_wins_over_the_walk_pick() {
    let mut identity = IdentityMap::new();
    identity.insert(ProcessIdentity {
        cgroup_id: 8576,
        uid: 1000,
        comm: "sudo".to_string(),
    });
    assert_eq!(
        census_label(8576, Some("sleep"), &identity),
        "cg:8576 (sleep)",
        "the operator's own word, not the newest spawn"
    );
}

/// The word branch with no live member keeps the ghost-row marker —
/// the marker names what the walk owns, never what the word says.
#[test]
fn census_label_word_keeps_the_ghost_marker() {
    let identity = IdentityMap::new();
    assert_eq!(
        census_label(8576, Some("sleep"), &identity),
        "cg:8576 (sleep) (no live member)"
    );
}

/// No word (a cg:<id> row, a pre-ledger pin, an empty row): the walk
/// label keeps its duty — byte for byte the pre-W4 shape, both the
/// vouched-for and the marked branches.
#[test]
fn census_label_absent_word_keeps_the_walk_law() {
    let mut identity = IdentityMap::new();
    identity.insert(ProcessIdentity {
        cgroup_id: 8486,
        uid: 1000,
        comm: "brave".to_string(),
    });
    assert_eq!(
        census_label(8486, None, &identity),
        "cg:8486 (brave)",
        "a vouched-for walk row keeps the plain label"
    );
    assert_eq!(
        census_label(14696, None, &identity),
        "cg:14696 (no live member)",
        "a walk row with no live member keeps the marker"
    );
    assert_eq!(
        census_label(14696, Some(""), &identity),
        "cg:14696 (no live member)",
        "an empty ledger row is no row at all — the walk law stands"
    );
}

// ── the merge law (the JSON document's census_label_full twin) ─

/// The F1 full-fidelity law one branch over: the typed word is
/// uncapped by construction, so the word branch is the same cell the
/// human table prints; the walk rows keep status_label_full's
/// enriched door (here: the marked no-member branch).
#[test]
fn census_label_full_word_branch_matches_the_human_cell() {
    let identity = IdentityMap::new();
    assert_eq!(
        census_label_full(8576, Some("sleep"), &identity),
        census_label(8576, Some("sleep"), &identity),
        "one word, one cell — the two twins agree on worded rows"
    );
    assert_eq!(
        census_label_full(14696, None, &identity),
        "cg:14696 (no live member)",
        "the walk rows ride status_label_full unchanged"
    );
}

// ── the census-sweep decision (the Either law, in-module) ──────

/// The sweep's gate mirrors reclaim.rs's Either law verbatim: a row
/// survives when EITHER direction's live policy names it, dies when
/// neither does. The pure shape here is the same filter the sweep
/// applies over read_all_rows — pinned by the law, not the I/O.
#[test]
fn sweep_gate_is_the_either_law() {
    let dl_live: HashSet<u32> = [8576].into_iter().collect();
    let ul_live: HashSet<u32> = [8486].into_iter().collect();
    let rows_keys: [u32; 3] = [8576, 8486, 1234];
    let orphans: Vec<u32> = rows_keys
        .iter()
        .copied()
        .filter(|k| !dl_live.contains(k) && !ul_live.contains(k))
        .collect();
    assert_eq!(
        orphans,
        vec![1234],
        "either leg keeps the word, none kills it"
    );
}
