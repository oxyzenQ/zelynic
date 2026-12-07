// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The one-walk name-set resolver (NIGHT-hunt-28: hunt-27's named
//! residual #1 closed — the name-list lane's O(N x /proc) class,
//! the same quadratic improve-50 closed for numeric ids). Every
//! name-list consumer in the estate resolves through this file:
//! the strict/block multi applies, the root-catch-all guard, the
//! eagle-eyes depth report, and the single-name spellings through
//! the thin wrappers their callers own. One walker, three
//! reductions, no per-site drift class.

use std::collections::{HashMap, HashSet};
use std::fs;

use super::{pid_cgroup_id, pid_names};

/// Resolve a SET of process names in ONE /proc walk: the answer to
/// "a `::` list with a thousand names costs a thousand full
/// /proc walks" (the group lane's pre-improve-50 cost, when the
/// verb still spelled itself strict-multi). For every pid the walk reads exactly one comm
/// through the canonical boundary (NIGHT-optimized-1 — `pid_names`,
/// so a prctl-spoofed comm can never match one thing and display
/// another); a pid whose comm matches a wanted name pays one more
/// read (its cgroup, through the canonical `pid_cgroup_id` boundary
/// the identity walk and connection walk share); every other pid
/// costs nothing further. The walk therefore costs what ONE name's
/// walk always cost, whatever N grows to.
///
/// The match set is BOTH name halves (night-cafe-1, F1): the display
/// name (the capped label every prose cell prints) AND the uncapped
/// enriched name when the display cap cut one — `strict
/// polkit-kde-authentication-agent` (the name the JSON documents
/// print, the name a script reads) resolves exactly like the display
/// spelling does. A pid that matches registers under EVERY wanted
/// spelling it matched, so both forms keep their own resolution
/// evidence; the pairs are identical either way.
///
/// Returns, per LOWERCASED name, the `(pid, cgroup_id)` pairs the
/// walk accepted, in /proc order — the exact matched-pairs evidence
/// the per-name walk collected (NIGHT-hunt-9's verbose trace input,
/// multiple pids sharing one cgroup included). A name with no live
/// match is simply absent from the map; callers own the empty-case
/// semantics (the graceful no-match lanes they always owned). An
/// empty name list never touches /proc — the pure-id sweep lists
/// ride the guard at zero walk cost, exactly as before.
pub fn resolve_name_set(names: &[String]) -> HashMap<String, Vec<(u32, u32)>> {
    let wanted: HashSet<String> = names.iter().map(|n| n.to_lowercase()).collect();
    let mut out: HashMap<String, Vec<(u32, u32)>> = HashMap::with_capacity(wanted.len());
    if wanted.is_empty() {
        return out;
    }
    let Ok(entries) = fs::read_dir("/proc") else {
        return out;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Some((comm, full)) = pid_names(pid) else {
            continue;
        };
        let comm_lower = comm.to_lowercase();
        let full_lower = full.as_deref().map(|f| f.to_lowercase());
        let keys: Vec<&str> = [
            Some(comm_lower.as_str()),
            full_lower.as_deref().filter(|f| *f != comm_lower.as_str()),
        ]
        .into_iter()
        .flatten()
        .filter(|k| wanted.contains(*k))
        .collect();
        if keys.is_empty() {
            continue;
        }
        let Some(cgroup_id) = pid_cgroup_id(pid) else {
            continue;
        };
        for key in keys {
            out.entry(key.to_string())
                .or_default()
                .push((pid, cgroup_id));
        }
    }
    out
}

/// Reduce one name's matched `(pid, cgroup_id)` pairs to its
/// cgroup ids, deduped first-seen — the exact reduction the
/// per-name walk owned: two pids sharing one cgroup resolve it
/// once (NIGHT-hunt-8's aria2c/alacritty shape), two names sharing
/// a cgroup is the CALLER's dedup concern (depthbore-1's
/// cross-target retain). Pure over its input, so the dedup and
/// order contracts pin rootlessly.
pub fn matched_pairs_to_ids(pairs: &[(u32, u32)]) -> Vec<u32> {
    let mut ids: Vec<u32> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for (_, cgroup_id) in pairs {
        if seen.insert(*cgroup_id) {
            ids.push(*cgroup_id);
        }
    }
    ids
}

// NIGHT-hunt-28: the walker's own pins — the pure reduction, the
// live walk against the test process itself, and the empty-list
// no-walk contract — #[path]-wired across trees (cosmostrix
// Pattern C), exactly like the identity pins one mod up.
#[cfg(test)]
#[path = "../../../test/ebpf/identity/name_walk_tests.rs"]
mod tests;
