// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Unit pins for the reclaim surface — kept in the repo's single test/
//! tree (NIGHT-hunt-17, cosmostrix Pattern C) and #[path]-wired from
//! reclaim.rs. Covers the NIGHT-improve-10 trace wording; the
//! ENOENT-vs-failure classification of the shared tri-state delete
//! contract is pinned once in policy_tests.rs (map_error_means_absent
//! lives in lanes.rs since the NIGHT-perf-0 split, its pin tests
//! travel with the contract's consumers, not the definition — the
//! glob from policy.rs keeps them running against the moved
//! definition).

use std::collections::HashSet;

use super::*;
// The unstrict partial-failure pin (moved with its subject from
// policy_tests.rs, NIGHT-improve-29's 500-LOC split): the survivor
// lines come from the policy module (pub(super) there), the
// direction type from the shared types module.
use super::super::policy::policy_survivor_line;
use super::super::types::Direction;

/// NIGHT-improve-10 drift pins: the reclaim trace wording names the
/// LTS budget explicitly — it is the diagnostic surface that tells an
/// owner why unstrict now touches three extra maps.

#[test]
fn reclaim_trace_line_singular_and_plural() {
    assert_eq!(
        reclaim_trace_line(42, 1),
        "[limiter] cg:42 reclaimed 1 stale state entry — \
         bucket/ring/stats slots returned to the 1024-entry LTS budget"
    );
    assert_eq!(
        reclaim_trace_line(7, 3),
        "[limiter] cg:7 reclaimed 3 stale state entries — \
         bucket/ring/stats slots returned to the 1024-entry LTS budget"
    );
}

#[test]
fn unstrict_partial_failure_line_reports_removed_and_survivors() {
    assert_eq!(
        unstrict_partial_failure_line(3, &[policy_survivor_line(73386, Direction::Download)]),
        "removed 3 policies, but 1 is still enforced: cg:73386 download — \
         run 'zelynic recover' if this persists"
    );
    assert_eq!(
        unstrict_partial_failure_line(
            1,
            &[
                policy_survivor_line(73386, Direction::Download),
                policy_survivor_line(73390, Direction::Upload),
            ]
        ),
        "removed 1 policy, but 2 are still enforced: cg:73386 download, \
         cg:73390 upload — run 'zelynic recover' if this persists"
    );
}

// ── the NIGHT-lts-7 dead-group reclaim (the 256-slot budget) ───────────────

/// The decision core: a captured group dies only when no live policy
/// references it. The sentinel 0 (individual buckets) never counts;
/// duplicates collapse (one old group overwritten across many member
/// policies is ONE dead group); the result is sorted for
/// deterministic verbose traces.
#[test]
fn dead_groups_keeps_referenced_groups_and_drops_the_rest() {
    // Two dead groups, one survivor, one sentinel, one duplicate.
    let captured = [500, 300, 0, 500];
    let live = [400, 300, 0];
    assert_eq!(dead_groups(&captured, &live), vec![500]);
    // Nothing live: every real captured group dies, sorted, once.
    assert_eq!(dead_groups(&[900, 100, 900, 0], &[]), vec![100, 900]);
    // Everything still referenced: nothing dies.
    assert_eq!(dead_groups(&[300, 400], &[400, 300]), Vec::<u32>::new());
    // Empty capture: the sweep is a no-op.
    assert_eq!(dead_groups(&[], &[42]), Vec::<u32>::new());
}

/// The group reclaim's verbose trace names the 256-slot budget — the
/// diagnostic that tells an owner why an unstrict after a group-lane
/// touches the shared-bucket maps (NIGHT-lts-7).
#[test]
fn group_reclaim_trace_line_singular_and_plural() {
    assert_eq!(
        group_reclaim_trace_line(1234, 1),
        "[limiter] group:1234 reclaimed 1 shared-bucket slot — \
         the group's last reference is gone, slots returned to the 256-entry budget"
    );
    assert_eq!(
        group_reclaim_trace_line(99, 2),
        "[limiter] group:99 reclaimed 2 shared-bucket slots — \
         the group's last reference is gone, slots returned to the 256-entry budget"
    );
}

// ── the NIGHT-hunt-34 orphan-census sweep (the baseline panel's
// retire_dead; the census-bounded families' crash-residue collector)

/// The decision core's per-leg gates mirror reclaim_cgroup_state's
/// own flags: a dl-live root keeps its dl bucket/ring but loses its
/// ul state; the combined families (stats, window) survive on either
/// leg; a root no leg names is an orphan in every family. The output
/// is sorted for deterministic traces.
#[test]
fn census_orphans_mirror_the_reclaim_gates() {
    let dl_live: HashSet<u32> = [10, 20].into_iter().collect();
    let ul_live: HashSet<u32> = [20, 30].into_iter().collect();
    // 10: dl-only live. 20: both live. 30: ul-only live. 40: dead.
    let keys = [40, 30, 20, 10];

    // The dl family (bucket_dl, ring_dl): only the dl row keeps it.
    assert_eq!(
        census_orphans(&keys, &dl_live, &ul_live, CensusLeg::Download),
        vec![30, 40]
    );
    // The ul family (bucket_ul, ring_ul): only the ul row keeps it.
    assert_eq!(
        census_orphans(&keys, &dl_live, &ul_live, CensusLeg::Upload),
        vec![10, 40]
    );
    // The combined family (stats, window): either leg keeps it.
    assert_eq!(
        census_orphans(&keys, &dl_live, &ul_live, CensusLeg::Either),
        vec![40]
    );
    // Empty census (no policies at all): every key is an orphan —
    // the crash-tail shape where the policy delete landed but the
    // state delete never did, for every root at once.
    let none: HashSet<u32> = HashSet::new();
    assert_eq!(
        census_orphans(&keys, &none, &none, CensusLeg::Either),
        vec![10, 20, 30, 40]
    );
    // Empty family: the sweep is a no-op.
    assert_eq!(
        census_orphans(&[], &dl_live, &ul_live, CensusLeg::Either),
        Vec::<u32>::new()
    );
}

/// The orphan-census sweep's verbose trace names the census budget —
/// the diagnostic that tells an owner why a visit after a crashed
/// removal touched the state maps again (NIGHT-hunt-34).
#[test]
fn census_sweep_trace_line_singular_and_plural() {
    assert_eq!(
        census_sweep_trace_line("rate_ring_dl", 1),
        "[limiter] rate_ring_dl: reclaimed 1 orphaned entry — no policy row names it, \
         slot returned to the census budget"
    );
    assert_eq!(
        census_sweep_trace_line("cgroup_limiter_stats", 3),
        "[limiter] cgroup_limiter_stats: reclaimed 3 orphaned entries — no policy row names it, \
         slot returned to the census budget"
    );
}
