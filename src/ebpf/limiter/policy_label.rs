// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The policy-name ledger (night-focus-4, the owner's W4 decision):
//! the matched word an apply confirmation names — `limited cg:8576
//! (sleep)` — persisted in a userspace-only pinned map beside the
//! policies, so the census surfaces (the status table, the status
//! JSON document, the depth report's headline and its JSON `name`)
//! carry the operator's own word end to end. The battery's R11/R12
//! find: the apply line spoke the typed word while status and the
//! depth report re-quoted the walk's census pick (the newest spawn —
//! `sudo` over `sleep`); the ledger closes that gap WITHOUT touching
//! the kernel contract — no schema bump, no reload, no re-apply: the
//! enforcement program never reads this map.
//!
//! The map is a plain hash (u32 cgroup id -> the fixed 64-byte word),
//! created + pinned on the first name-origin apply, so a pin from a
//! pre-ledger binary simply has no rows (absent pin = the walk label,
//! the honest degrade). The lifecycle rides the policy census — the
//! window row's law: written when a policy row is born, removed when
//! both legs die (reclaim.rs's stats gate), swept with the other
//! census-bounded families when no policy row names it anymore.
//! cg:<id> and container rows keep the walk's label — no typed word
//! exists to prefer there (the matched-name law's own boundary, the
//! label_matched doc's ruling stands for them).
//!
//! The acquisition lane is deliberately NOT lanes.rs's
//! `with_u32_map`: that lane reads the loaded object's map when one
//! is live, and the ledger is not in the object — every access here
//! goes through the pin (created on demand for writes), the same
//! standalone shape attach's schema_version stamp is sanctioned for.
//! The architecture pin's tripwire stays satisfied: no direct map
//! mutation site lives here — this module only ever opens, creates,
//! inserts and removes through aya's typed map handles on its own
//! pin. Best-effort by contract: a failed ledger write warns
//! and never fails the apply it decorates — the words are display
//! sugar, the policies are the enforcement.

use std::collections::{HashMap, HashSet};

use anyhow::{Result, anyhow};
use aya::maps::{HashMap as BpfHashMap, MapData};

use super::lanes::map_error_means_absent;
use crate::ebpf::identity::IdentityMap;
use crate::ebpf::pin::{PIN_MAP_POLICY_LABEL, open_pinned_hash_map};

/// The word's byte budget (the fixed map value width). Typed words
/// past the cap truncate — display sugar, never enforcement state,
/// and the announce the word rides has always been a one-line cell.
pub(crate) const POLICY_LABEL_BYTES: usize = 64;

/// The ledger row: the word's UTF-8 bytes, zero-padded to the cap.
pub(crate) type PolicyLabelRaw = [u8; POLICY_LABEL_BYTES];

/// The map's capacity — the policy census budget's own shape (the
/// policy maps hold 1024 leaves; the ledger never outgrows the census
/// it mirrors, and the sweep below keeps it honest).
const LABEL_MAP_MAX_ENTRIES: u32 = 1024;

// ── the pure codec ─────────────────────────────────────────────

/// Encode a typed word into the fixed row: bytes up to the cap, zero
/// padding past them. Pure so the byte law is unit-pinnable.
fn word_to_raw(word: &str) -> PolicyLabelRaw {
    let mut raw = [0u8; POLICY_LABEL_BYTES];
    for (i, b) in word.as_bytes().iter().take(POLICY_LABEL_BYTES).enumerate() {
        raw[i] = *b;
    }
    raw
}

/// Decode a row into the word: bytes up to the first zero (the
/// padding's law), lossy on a non-UTF-8 tail — an argv word is always
/// UTF-8, the lossy form only ever meets a hostile pin. Pure.
fn raw_to_word(raw: &PolicyLabelRaw) -> String {
    let end = raw
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(POLICY_LABEL_BYTES);
    String::from_utf8_lossy(&raw[..end]).into_owned()
}

// ── the pin-only acquisition lane ──────────────────────────────

/// Run `op` against the pinned ledger, creating + pinning it first
/// when `create_if_absent` and no pin exists yet (the first
/// name-origin apply). The pin's absence on a read/remove lane is
/// `Ok(None)` — a pre-ledger pin, a cg:<id>-only fleet, and any
/// caller that never wrote a word all read as "no rows", the honest
/// degrade. `Ok(None)` can also mean a concurrent apply won the
/// create: the pin exists by the time this process tried to pin its
/// own, and the reopen below serves it.
fn with_label_map<R>(
    create_if_absent: bool,
    op: impl FnOnce(&mut BpfHashMap<&mut MapData, u32, PolicyLabelRaw>) -> Result<R>,
) -> Result<Option<R>> {
    if !std::path::Path::new(PIN_MAP_POLICY_LABEL).exists() {
        if !create_if_absent {
            return Ok(None);
        }
        let created = BpfHashMap::<MapData, u32, PolicyLabelRaw>::create(LABEL_MAP_MAX_ENTRIES, 0)
            .map_err(|e| anyhow!("failed to create the policy-name ledger: {e}"))?;
        if let Err(e) = created.pin(PIN_MAP_POLICY_LABEL) {
            // A concurrent apply won the create and pinned its own —
            // the pin exists now, the reopen below serves it. Any
            // other pin failure (a read-only bpffs) is real.
            if !std::path::Path::new(PIN_MAP_POLICY_LABEL).exists() {
                return Err(anyhow!("failed to pin {PIN_MAP_POLICY_LABEL}: {e}"));
            }
        }
    }
    let mut map_obj = open_pinned_hash_map(PIN_MAP_POLICY_LABEL)?;
    let mut map: BpfHashMap<&mut MapData, u32, PolicyLabelRaw> = BpfHashMap::try_from(&mut map_obj)
        .map_err(|e| {
            anyhow!("failed to open the policy-name ledger {PIN_MAP_POLICY_LABEL}: {e}")
        })?;
    Ok(Some(op(&mut map)?))
}

// ── the write, read and remove rows ────────────────────────────

/// Write one ledger row per resolved cgroup — the apply family's
/// seam (strict.rs / block.rs, right after `apply_single` lands).
/// Best-effort: a failed write warns once (grey, one line) and never
/// fails the apply it decorates.
pub(crate) fn write_rows(cgroup_ids: &[u32], word: &str) {
    if word.is_empty() || cgroup_ids.is_empty() {
        return;
    }
    let raw = word_to_raw(word);
    let mut warned = false;
    for id in cgroup_ids {
        let outcome = with_label_map(true, |map| {
            map.insert(id, &raw, 0)
                .map_err(|e| anyhow!("failed to write the policy-name row for cg:{id}: {e}"))
        });
        if let Err(e) = outcome
            && !warned
        {
            eprintln_safe!(
                "{}",
                crate::output::grey(&format!("[limiter] policy-name ledger: {e}"))
            );
            warned = true;
        }
    }
}

/// Read every ledger row in one open — the status/JSON/depth
/// readers' lane (a per-row open would be one open per census row).
/// An absent or unreadable pin reads as empty: the walk label stands,
/// the honest degrade every absence here takes.
pub(crate) fn read_all_rows() -> HashMap<u32, String> {
    let outcome = with_label_map(false, |map| {
        Ok(map
            .iter()
            .flatten()
            .map(|(id, raw)| (id, raw_to_word(&raw)))
            .collect::<HashMap<u32, String>>())
    });
    outcome.unwrap_or_default().unwrap_or_default()
}

/// Remove one row — the reclaim funnel's label leg (reclaim.rs's
/// stats gate: the row dies when both policy legs die, the window
/// row's law). Absent pin = nothing to remove, `Ok(false)`.
pub(crate) fn remove_row(cgroup_id: u32) -> Result<bool> {
    with_label_map(false, |map| match map.remove(&cgroup_id) {
        Ok(()) => Ok(true),
        Err(e) if map_error_means_absent(&e) => Ok(false),
        Err(e) => Err(anyhow!(
            "failed to delete the policy-name row for cg:{cgroup_id}: {e}"
        )),
    })
    .map(|removed| removed.unwrap_or(false))
}

/// The ledger's census-sweep leg (reclaim.rs's family, one member
/// over): delete every row whose cgroup neither direction's live
/// policy names — a failed or interrupted reclaim's residue. Ride
/// [`super::reclaim::LimiterExt::sweep_census_orphans`]'s census; the
/// gates mirror its Either law verbatim, so the sweep can never
/// remove a word a live leg still owns. Best-effort, verbose-traced.
pub(crate) fn sweep_orphans(dl_live: &HashSet<u32>, ul_live: &HashSet<u32>) -> usize {
    let rows = read_all_rows();
    if rows.is_empty() {
        return 0;
    }
    let orphans: Vec<u32> = rows
        .keys()
        .copied()
        .filter(|k| !dl_live.contains(k) && !ul_live.contains(k))
        .collect();
    if orphans.is_empty() {
        return 0;
    }
    let mut landed = 0usize;
    for id in orphans {
        if let Ok(true) = remove_row(id) {
            landed += 1;
        }
    }
    if landed > 0 {
        crate::output::verbose::vlog_line!(super::reclaim::census_sweep_trace_line(
            PIN_MAP_POLICY_LABEL,
            landed
        ));
    }
    landed
}

// ── the display merge (the census law's new member) ────────────

/// The word branch both display twins share: the row's own word plus
/// the ghost-row marker the walk owes when nobody lives there (the
/// marker names what the walk owns, never what the word says — the
/// status_label doc's law stands under the word too).
fn word_label(cgroup_id: u32, word: &str, identity: &IdentityMap) -> String {
    let mut out = format!("cg:{cgroup_id} ({word})");
    if identity.get(cgroup_id).is_none() {
        out.push_str(" (no live member)");
    }
    out
}

/// The status table's label cell with the ledger word preferred
/// (night-focus-4, W4): the typed word IS what the operator asked to
/// limit, so the census surfaces name it — the walk's census pick
/// stays the duty of the rows without a word (cg:<id>, containers,
/// pre-ledger pins). Pure over its inputs; the caller reads the rows.
pub(crate) fn census_label(cgroup_id: u32, ledger: Option<&str>, identity: &IdentityMap) -> String {
    match ledger {
        Some(word) if !word.is_empty() => word_label(cgroup_id, word, identity),
        _ => identity.status_label(cgroup_id),
    }
}

/// The machine document's twin (the F1 full-fidelity law one branch
/// over): the typed word is uncapped by construction; the walk rows
/// keep status_label_full's enriched door.
pub(crate) fn census_label_full(
    cgroup_id: u32,
    ledger: Option<&str>,
    identity: &IdentityMap,
) -> String {
    match ledger {
        Some(word) if !word.is_empty() => word_label(cgroup_id, word, identity),
        _ => identity.status_label_full(cgroup_id),
    }
}

// NIGHT-hunt-17: pins live under the single test/ tree, #[path]-wired
// across trees (cosmostrix Pattern C).
#[cfg(test)]
#[path = "../../../test/ebpf/limiter/policy_label_tests.rs"]
mod policy_label_tests;
