// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Unit pins for the policy surface — kept in the repo's single test/
//! tree (NIGHT-hunt-17, cosmostrix Pattern C) and #[path]-wired from
//! policy.rs to hold the module under the LOC cap (the check-loc
//! policy). Covers the NIGHT-hunt-9 trace wording and the
//! NIGHT-hunt-20 mid-flight error-path contract: rollback reporting,
//! ENOENT-vs-failure classification, and partial-removal honesty.

use super::*;
// The ENOENT classification pins construct map errors directly —
// the type lives in aya, imported here since the definition moved to
// reclaim.rs and policy.rs no longer re-exports it via glob.
use aya::maps::MapError;
// night-during's resolve split moved resolution_trace_line's user
// out of policy.rs, so the glob re-export went with it — the pins
// import the formatter from its home (policy_lines) directly.
use super::super::policy_lines::{policy_write_line, resolution_trace_line};

/// NIGHT-hunt-9 drift pins: the verbose trace wording is part of the
/// diagnostic contract owners debug against — exact strings, pinned.

#[test]
fn policy_write_line_names_cgroup_direction_rate_and_burst() {
    assert_eq!(
        policy_write_line(73386, Direction::Download, 100_000, 0, 0),
        "[limiter] cg:73386 download → 100.0 KB/s (burst 100.0 KB)"
    );
    assert_eq!(
        policy_write_line(1, Direction::Upload, 1_000_000, 0, 0),
        "[limiter] cg:1 upload → 1.0 MB/s (burst 1.0 MB)"
    );
}

#[test]
fn policy_write_line_blocks_show_blocked_rate_and_floor_burst() {
    // Block commands write rate 0: the trace must say BLOCKED and
    // show the 64 KiB GSO super-packet floor (NIGHT-lts-8:
    // default_burst clamps to BURST_FLOOR_BYTES = 65,536). The burst
    // renders through the EXACT twin since NIGHT-hunt-Z7 — 65,536 B
    // is "65.536 KB", the one-decimal "65.5 KB" hid 36 B of the
    // kernel's own floor constant.
    assert_eq!(
        policy_write_line(73386, Direction::Download, 0, 0, 0),
        "[limiter] cg:73386 download → BLOCKED (burst 65.536 KB)"
    );
}

#[test]
fn policy_write_line_renders_configured_rates_exactly() {
    // NIGHT-hunt-Z7 (the owner's `-d 100.51kb` find): a configured
    // rate traces through the exact round-trip twin — the
    // one-decimal "100.5 KB/s" hid 10 B/s of the typed number.
    assert_eq!(
        policy_write_line(70896, Direction::Download, 100_510, 0, 0),
        "[limiter] cg:70896 download → 100.51 KB/s (burst 100.51 KB)"
    );
    // A configured 1 TB/s ceiling renders its own tier exactly.
    assert_eq!(
        policy_write_line(1, Direction::Download, 1_000_000_000_000, 0, 0),
        "[limiter] cg:1 download → 1.0 TB/s (burst 100.0 MB)"
    );
}

#[test]
fn resolution_trace_line_reports_processes_per_cgroup_deterministically() {
    // Two processes share cg:73386 (the NIGHT-hunt-8 lie: one cgroup
    // hosting several processes), one more lands in cg:73390.
    // BTreeMap keeps the cgroup order stable regardless of walk order.
    // night-ux-2: the noun is "processes" — the depth report's summary
    // speaks the same word, so a count difference across the two
    // surfaces reads as a snapshot race, not a unit change.
    assert_eq!(
        resolution_trace_line("brave", &[(202, 73386), (101, 73386), (303, 73390)]),
        "[limiter] 'brave' resolved: cg:73386 (2 processes), cg:73390 (1 process)"
    );
    assert_eq!(
        resolution_trace_line("curl", &[(101, 73386)]),
        "[limiter] 'curl' resolved: cg:73386 (1 process)"
    );
}

#[test]
fn resolution_trace_line_points_at_list_apps_when_nothing_matches() {
    assert_eq!(
        resolution_trace_line("nonexistent-app", &[]),
        "[limiter] 'nonexistent-app': no process matched in /proc walk — \
         try 'zelynic list-apps'"
    );
}

/// NIGHT-hunt-20 drift pins: the mid-flight error-path contract.
/// NIGHT-audit-1 task 16 widened the family: reads carry their own
/// absent shape (`MapError::KeyNotFound` — aya 0.14's get folds the
/// lookup syscall's ENOENT into Ok(None) before it can ride a
/// SyscallError), pinned here beside the delete shape so neither
/// half of the contract can drift again.

#[test]
fn map_error_means_absent_classifies_the_absent_family() {
    use aya::sys::SyscallError;

    fn syscall_err(code: i32) -> MapError {
        MapError::SyscallError(SyscallError {
            call: "bpf_map_delete_elem",
            io_error: std::io::Error::from_raw_os_error(code),
        })
    }

    // ENOENT — the one errno that means "key absent" (the delete
    // shape; the lookup shape never reaches the syscall wrapper).
    assert!(map_error_means_absent(&syscall_err(2)));

    // The read shape (night-audit-1 task 16, the supermassive
    // catch): aya 0.14's HashMap::get on an absent row — the error
    // `strict` (the era's strict-single) on a fresh cgroup once died on.
    assert!(map_error_means_absent(&MapError::KeyNotFound));

    // Real delete failures — the policy may still be enforced, so
    // these must NEVER read as "not found" (the old Err(_) => Ok(false)
    // conflation is exactly the silent-enforcement trap this closes).
    for code in [
        1,  /* EPERM */
        12, /* ENOMEM */
        13, /* EACCES */
        22, /* EINVAL */
    ] {
        assert!(
            !map_error_means_absent(&syscall_err(code)),
            "errno {code} must not classify as absent"
        );
    }

    // Non-syscall map errors (e.g. wrong map type) are never "absent".
    assert!(!map_error_means_absent(&MapError::InvalidMapType {
        map_type: 1
    }));
}

#[test]
fn partial_apply_failure_line_pins_both_rollback_outcomes() {
    // Clean rollback: strict all-or-nothing held — the error says so
    // instead of leaving the owner to wonder what survived.
    assert_eq!(
        partial_apply_failure_line("Failed to write policy: map full", 3, &[]),
        "Failed to write policy: map full — apply rolled back (3 partial policies), \
         no residue"
    );
    assert_eq!(
        partial_apply_failure_line("Failed to write policy: map full", 1, &[]),
        "Failed to write policy: map full — apply rolled back (1 partial policy), \
         no residue"
    );

    // Incomplete rollback: the survivors are named, never hidden.
    assert_eq!(
        partial_apply_failure_line(
            "Failed to write policy: map full",
            2,
            &[
                policy_survivor_line(73386, Direction::Download),
                policy_survivor_line(73390, Direction::Upload),
            ]
        ),
        "Failed to write policy: map full — rollback incomplete, still enforced: \
         cg:73386 download, cg:73390 upload; run 'zelynic unstrict' to clear"
    );
}

#[test]
fn policy_survivor_line_matches_the_trace_cg_style() {
    assert_eq!(
        policy_survivor_line(73386, Direction::Download),
        "cg:73386 download"
    );
    assert_eq!(policy_survivor_line(1, Direction::Upload), "cg:1 upload");
}

// ── NIGHT-master-3: the group-id mixer pins ───────────────────────────────

// group_id_from arrives through the `use super::*` glob above (the
// parent policy.rs imports it from types.rs — the same path every
// other pinned helper in this file rides).

/// The mixer never hands back the individual-bucket sentinel: a
/// deterministic sweep over the pid/nanos corner space (both zero,
/// both small) must stay clear of 0 — a 0 group_id would silently
/// turn every group member into an individually-bucketed policy.
#[test]
fn group_id_from_never_returns_the_individual_sentinel() {
    for pid in [0u32, 1, 2, 42, 1000, u32::MAX] {
        for nanos in [0u64, 1, 2, 999, 1000, 1_000_000, u64::MAX] {
            assert_ne!(
                group_id_from(pid, nanos),
                0,
                "sentinel leak at pid={pid} nanos={nanos}"
            );
        }
    }
    // The wider sweep (1000 x 1000 deterministic pairs) rides the
    // same property — pure function, fixed inputs, zero flake.
    for pid in 0u32..1000 {
        for nanos in 0u64..1000 {
            assert_ne!(group_id_from(pid, nanos), 0);
        }
    }
}

/// The old derivation's failure mode, closed: same pid (pid-space
/// wrap), different nanos used to land inside one 1000-wide band —
/// a 1/1000 residue match meant two live groups sharing ONE bucket.
/// The mix must (a) stay deterministic, (b) separate consecutive
/// nanos, (c) show no 1000-wide banding across a same-pid sweep, and
/// (d) keep a 4096-sample sweep collision-free (deterministic
/// inputs, so this is a fixed property, not a probability).
#[test]
fn group_id_from_spreads_same_pid_pairs_across_the_space() {
    // (a) deterministic: same inputs, same id.
    assert_eq!(
        group_id_from(1234, 111_111_111),
        group_id_from(1234, 111_111_111)
    );
    // (b) consecutive nanos separate.
    assert_ne!(
        group_id_from(1234, 111_111_111),
        group_id_from(1234, 111_111_112)
    );
    // (c) no banding: the old scheme pinned every same-pid id inside
    // [pid*1000, pid*1000+999]; the mix's min/max across a 4096-sample
    // same-pid sweep must span far more than 1000.
    let ids: Vec<u32> = (0..4096u64).map(|n| group_id_from(1234, n)).collect();
    let max = ids.iter().copied().max().unwrap();
    let min = ids.iter().copied().min().unwrap();
    assert!(
        u64::from(max) - u64::from(min) > 100_000,
        "same-pid ids must not band into the old 1000-wide window: min={min} max={max}"
    );
    // (d) distinct across the sweep (the old scheme could only ever
    // produce 1000 distinct values here; the mix's 4096 must be 4096).
    let unique: std::collections::HashSet<u32> = ids.iter().copied().collect();
    assert_eq!(
        unique.len(),
        ids.len(),
        "mixer collision inside a same-pid sweep"
    );
}

/// improve-40 (schema v24): a bracketed row's trace carries the
/// pair beside the burst — the exact-twin law, only the sides that
/// are set (the zero sentinel stays silent, the lean-row shape).
#[test]
fn policy_write_line_names_the_guarantee_bracket() {
    assert_eq!(
        policy_write_line(73386, Direction::Download, 1_000_000, 100_000, 300_000),
        "[limiter] cg:73386 download → 1.0 MB/s (burst 1.0 MB, floor 100.0 KB/s ceil 300.0 KB/s)"
    );
    assert_eq!(
        policy_write_line(73386, Direction::Download, 1_000_000, 0, 300_000),
        "[limiter] cg:73386 download → 1.0 MB/s (burst 1.0 MB, ceil 300.0 KB/s)"
    );
    // The zero sentinel: no bracket tail at all (the lean row).
    assert_eq!(
        policy_write_line(73386, Direction::Download, 1_000_000, 0, 0),
        "[limiter] cg:73386 download → 1.0 MB/s (burst 1.0 MB)"
    );
}

/// NIGHT-hunt-27: the sweep lane's capacity admission — the pure
/// rule the sweeps (s --all / b --all) ride past the policy family's
/// 1024-row
/// ceiling. The contract: already-live ids always admit (an
/// overwrite costs no new slot), fresh ids admit first-seen while
/// `free` lasts, the remainder counts as saturated, and the output
/// order preserves the input order (the identity walk's order
/// decides who saturates in — never hash order).
#[test]
fn capacity_admit_passes_live_ids_without_cost() {
    let live: std::collections::HashSet<u32> = [10u32, 11, 12].into_iter().collect();
    let ids = [10, 11, 12];
    let (admitted, saturated) = capacity_admit(&ids, &live, 0);
    assert_eq!(
        admitted,
        vec![10, 11, 12],
        "live rows re-limit freely at zero free"
    );
    assert_eq!(saturated, 0, "no fresh ids were skipped");
}

#[test]
fn capacity_admit_truncates_fresh_first_seen() {
    let live: std::collections::HashSet<u32> = [7u32].into_iter().collect();
    let ids = [100, 101, 7, 102, 103];
    let (admitted, saturated) = capacity_admit(&ids, &live, 2);
    assert_eq!(
        admitted,
        vec![100, 101, 7],
        "two fresh (first-seen) + the live row that costs no slot"
    );
    assert_eq!(
        saturated, 2,
        "the fresh ids past `free` (102, 103) saturate out"
    );
}

#[test]
fn capacity_admit_zero_free_saturates_every_fresh_id() {
    let live: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let ids = [1u32, 2, 3];
    let (admitted, saturated) = capacity_admit(&ids, &live, 0);
    assert!(admitted.is_empty(), "a full map admits no fresh ids");
    assert_eq!(saturated, 3, "every id is counted as saturated");
    // The degenerate all-live list still admits at zero free.
    let live: std::collections::HashSet<u32> = [1u32, 2, 3].into_iter().collect();
    let (admitted, saturated) = capacity_admit(&ids, &live, 0);
    assert_eq!(admitted, vec![1, 2, 3]);
    assert_eq!(saturated, 0);
}

#[test]
fn capacity_admit_free_beyond_need_admits_all() {
    let live: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let ids = [5u32, 6];
    let (admitted, saturated) = capacity_admit(&ids, &live, 1024);
    assert_eq!(admitted, vec![5, 6], "a sparse host admits everything");
    assert_eq!(saturated, 0);
}

/// The userspace mirror must match the eBPF-side policy map size
/// (the burst-bound mirror's discipline: both sides pin the value,
/// the doc comment owns the sync rule). ebpf/src/bin/limiter.rs
/// defines cgroup_policy_dl/ul and the bucket/stats/window maps at
/// this same class — a drift here splits the sweep's admission
/// arithmetic from the kernel's real ceiling.
#[test]
fn policy_map_capacity_matches_the_kernel_side_class() {
    assert_eq!(
        POLICY_MAP_CAPACITY, 1024,
        "the sweep admission and the eBPF pinned maps must share one capacity class"
    );
}
