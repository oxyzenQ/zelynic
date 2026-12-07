// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The identity label family (night-focus-2's LOC-cap split — a pure
//! move, gates green in between): every display label the surfaces
//! print for a cgroup. The census `cg:<id> (<comm>)` form, the frame
//! pool's into-twin, the matched-name law the apply confirmations
//! ride, and the status/JSON twins with their no-live-member marker.
//! One concern, one module: the walk (mod.rs) fills the cache, this
//! module names what it found.

use super::IdentityMap;

impl IdentityMap {
    /// Get a short display label for a cgroup ID.
    ///
    /// Format: `cg:73386 (firefox)` if resolved, else `cg:73386`.
    pub fn label(&self, cgroup_id: u32) -> String {
        let mut out = String::new();
        self.write_label(cgroup_id, &mut out);
        out
    }

    /// The pooled twin (night-frontier-Z4): the same label bytes into
    /// a caller-owned String — the frame pool's row cells consume
    /// this form.
    pub fn write_label(&self, cgroup_id: u32, out: &mut String) {
        use std::fmt::Write as _;
        match self.get(cgroup_id) {
            Some(id) if !id.comm.is_empty() => {
                let _ = write!(out, "cg:{cgroup_id} ({})", id.comm);
            }
            _ => {
                let _ = write!(out, "cg:{cgroup_id}");
            }
        }
    }

    /// The matched-name twin of [`IdentityMap::label`] (night-focus-2):
    /// when the verb matched this cgroup THROUGH a typed process name,
    /// the confirmation row names THAT word — the walk's comm is the
    /// census pick (the newest spawn in a multi-process cgroup), not
    /// the request's own, and `strict sleep` printing `limited
    /// cg:8576 (sudo)` read as if the limit had missed the target the
    /// user asked for. `matched` rides only for name-origin rows; a
    /// cgroup-id or container row keeps the walk's label (no typed
    /// word exists to prefer there). The census surfaces (status, the
    /// depth report, the JSON document) stay on [`IdentityMap::label`]
    /// — they describe what LIVES in the cgroup, not what was typed.
    pub fn label_matched(&self, cgroup_id: u32, matched: Option<&str>) -> String {
        match matched {
            Some(name) if !name.is_empty() => format!("cg:{cgroup_id} ({name})"),
            _ => self.label(cgroup_id),
        }
    }

    /// The status surfaces' label (night-frontier hardening): the
    /// plain label, plus the no-live-member marker when the walk
    /// (pid-based — a live member would appear) cannot vouch for any
    /// member of this cgroup. The ghost-row shape the live session
    /// caught: a policy row that outlived its chromium printed as a
    /// bare `cg:` id and read like a healthy limit. The marker names
    /// ONLY what the walk owns — no live member. The cgroup directory
    /// can outlive its members (systemd scope cleanup is async), so
    /// the table never claims "gone": the death-proof zombie belt
    /// owns that verdict, `recover` owns the manual sweep. Shared by
    /// the human table and the JSON document — one truth, both
    /// surfaces, the consistency law the divergence pass enforces.
    pub fn status_label(&self, cgroup_id: u32) -> String {
        let base = self.label(cgroup_id);
        if self.get(cgroup_id).is_none() {
            format!("{base} (no live member)")
        } else {
            base
        }
    }

    /// The machine document's label (night-dragon-fly-1): the status
    /// label's full-fidelity twin, for the JSON lane only. The human
    /// label above rides the display-capped comm — its column budget
    /// owns the cap — but the `status --print-json` limits[] label is
    /// a machine field, and night-cafe-1 (F1) already ruled that the
    /// machine documents carry the UNCAPPED enriched name a script
    /// can match verbatim ("polkit-kde-authentication-agent-1", never
    /// the display artifact "polkit-kde-authenticati…"). The status
    /// lane was the surface F1 missed: list-apps and the eagle depth
    /// report got the full_name door, the status label kept printing
    /// the truncated comm into `jq '.limits[].label'`. This twin is
    /// that door: `full_name(id).unwrap_or(comm)` when a live member
    /// exists, the same `(no live member)` marker when the walk
    /// vouches for nobody — byte-identical to `status_label` on
    /// every short name, so only the cut names change bytes.
    pub fn status_label_full(&self, cgroup_id: u32) -> String {
        use std::fmt::Write as _;
        let mut out = String::new();
        match self.get(cgroup_id) {
            Some(id) if !id.comm.is_empty() => {
                let name = self.full_name(cgroup_id).unwrap_or(&id.comm);
                let _ = write!(out, "cg:{cgroup_id} ({name})");
            }
            _ => {
                let _ = write!(out, "cg:{cgroup_id}");
            }
        }
        if self.get(cgroup_id).is_none() {
            out.push_str(" (no live member)");
        }
        out
    }
}
