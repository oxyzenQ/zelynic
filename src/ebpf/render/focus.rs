// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Eagle-eyes focus renderer (NIGHT-boost-1): the deep single-target
//! view — per-direction deltas, rate, lifetime totals, and every
//! socket-holding process with its endpoints as a two-level tree
//! (NIGHT-boost-21), uncapped. Reached automatically when the
//! positional TARGETS spec is one token that resolves to one cgroup
//! (the old `observe --cgroup <id>` depth).
//!
//! NIGHT-boost-14 aligned the focus view with the ranked frame's
//! composition: the same breathing gap under the title, the process
//! lines capped to the terminal height (an honest "+N more hidden"
//! note instead of a clipped frame — the uncapped view still shows
//! everything on any sane terminal), and the signature footer pinned
//! near the bottom, never floating after the last detail line.
//!
//! NIGHT-boost-17 (improve-27): the session uptime rides below the
//! footer exactly like the ranked view — one monitor, one clock, two
//! views. NIGHT-engrave-2 adds the status line above it: the ranked
//! frame's relocated legend, one composition shared by both views.

use std::time::Duration;

use super::baseline::{BaselineLane, render_focus_row};
use super::footer::status_line_into;
use super::{FrameGeometry, SessionAcc, format_uptime_into, pooled_line, rate_bps, title_bar_into};
use crate::ebpf::connections::ConnectionMap;
use crate::ebpf::identity::IdentityMap;
use crate::ebpf::limiter::format_bytes_into;
use crate::ebpf::limiter::format_count_into;
use crate::ebpf::loader::CounterSummary;
use crate::output::{grey_open, reset, signature_footer};

/// The window's active cgroup ids — the movers, and only the
/// movers (a zero-delta id is absent by construction). Built
/// LAZILY by the board filter (only when a row actually misses
/// the identity map — every bench row and the vast majority of
/// real rows are live, and the set is pure per-frame cost for
/// them: the dead-transient belt must cost nothing on the happy
/// path). Pure over the summary — pinned in the eagle filter
/// pins.
#[must_use]
pub(super) fn window_active(summary: &CounterSummary) -> std::collections::HashSet<u32> {
    summary
        .cgroups
        .iter()
        .filter(|c| c.bytes > 0 || c.ingress_bytes > 0)
        .map(|c| c.cgroup_id)
        .collect()
}

/// The frame's board rows, filtered (NIGHT-hunt-Z1's monitor
/// residue close composed with the watched-set narrowing): dead
/// transients never board — no live identity entry and no window
/// traffic, the probe's sacrificial cgroups and every churned
/// scope — and `watched` narrows the frame to the resolved ids
/// when targets name any. Live rows pay ONE identity lookup (the
/// active set builds only on a miss, the belt's happy-path-zero
/// cost); the frame-level pin in the eagle filter pins carries the
/// verdict's three shapes.
///
/// night-frontier-Z13 stage 4c: the filters run IN PLACE — the
/// eagle frame composes its board in the session's capacity-warm
/// scratch and retains here, so the filter's own collect per frame
/// is gone. The active window stays lazily computed: it is only
/// built when an identity-unknown row must consult it.
pub(super) fn board_rows_in_place(
    board: &mut Vec<(u32, SessionAcc)>,
    identity: &IdentityMap,
    summary: &CounterSummary,
    watched: Option<&[u32]>,
) {
    let mut active = None;
    board.retain(|(id, _)| {
        identity.get(*id).is_some()
            || active
                .get_or_insert_with(|| window_active(summary))
                .contains(id)
    });
    board.retain(|(id, _)| watched.is_none_or(|ids| ids.contains(id)));
}

/// Render the focus frame for one cgroup.
///
/// The single-cgroup view switches to a key/value block: with one
/// process, the delta, rate, and lifetime totals are the interesting
/// numbers and a table wastes the width. Line-building contract per
/// the render tree (NIGHT-improve-2: the caller submits the vector
/// to the diff-based screen engine).
///
/// `geo` is the frame geometry (NIGHT-boost-14: the focus view pins
/// its footer the same way the ranked view does, so the layout is
/// height-aware here too — the caller already probed it once).
/// `uptime` (NIGHT-boost-17) is the monitor's session age, rendered
/// as the grey uptime line below the footer, the frame's last row.
/// `interval` is the configured cadence (the status line's identity)
/// and `span` the MEASURED poll-to-poll span (NIGHT-lts-3) the rate
/// row divides this frame's deltas by — the same honest denominator
/// the ranked table's rate columns use.
///
/// `baseline` (NIGHT-improve-1a, EAGLE EYES V2): the ring lens's
/// learned verdicts. One row joins the key/value block when the
/// focused cgroup is a policy ROOT (exact-id match — see
/// render/baseline.rs for the aggregate law that keeps an
/// ancestor's aggregate off a leaf it cannot be split back to).
#[allow(clippy::too_many_arguments)]
pub fn render_eagle_focus(
    lines: &mut Vec<String>,
    summary: &CounterSummary,
    identity: &IdentityMap,
    conns: Option<&ConnectionMap>,
    baseline: &BaselineLane,
    cgroup_id: u32,
    interval: Duration,
    span: Duration,
    uptime: Duration,
    geo: FrameGeometry,
    deep: bool,
) {
    // NIGHT-engrave-3: the focus title is identity only — the
    // legend's single home is the footer's status line, same as the
    // ranked view (the top-right hint pair retired).
    // night-frontier-Z11: the focus title rides a pooled scratch and
    // the identity's write_label twin — the format!'s owned String
    // was another named frame-path allocation.
    let mut title_core = pooled_line();
    {
        use std::fmt::Write as _;
        let _ = write!(title_core, "zelynic eagle-eyes — ");
    }
    identity.write_label(cgroup_id, &mut title_core);
    // NIGHT-boost-20: the frame wears gradient rails with rounded
    // corners — compose into the bordered inset, flank at the end.
    let full_width = geo.width;
    let geo = super::border::content_geo(geo);
    // NIGHT-engrave-8: the bar composes at the FRAME's width —
    // one column inside the terminal — so wrap's leading inset
    // lands the corners one column from each edge.
    let mut bar = pooled_line();
    title_bar_into(
        &title_core,
        super::border::frame_width(full_width),
        &mut bar,
    );
    lines.push(bar);
    // night-frontier-Z13 stage 5c: the scratch returns to the pool —
    // the ranked frame's composition already recycles it (the same
    // twin call), and the focus frame's balance was EXACT: every slot
    // the frame popped was returned except this one, so the closing
    // row's pop starved every frame (one fresh carve plus one growth
    // realloc, the lens's own two-event receipt). One recycle, zero.
    super::pool::recycle_line(title_core);

    // The breathing gap (NIGHT-boost-14): same air under the title
    // as the ranked frame — one composition, two views. The blank
    // row pops the pool (night-frontier-Z13 stage 5b): the wrap's
    // rails grow a fresh zero-capacity String, the stage-4c
    // blank-row lesson the ranked frame already paid for.
    lines.push(pooled_line());

    // Overhead the fixed frame claims: title, gap, the six key/value
    // rows (the five observer rows plus the baseline row EAGLE EYES
    // V2 adds when the lens holds the focused cgroup), and the
    // pinned footer (blank + status + the engrave-3 gap + copyright
    // + uptime). The budget counts every fixed row exactly
    // (NIGHT-engrave-3 hunt find: the old constant sat one below the
    // real overhead, so a detail-full frame skipped the footer and
    // rendered short of the terminal height).
    const FOCUS_CHROME: usize = 13;

    if let Some(c) = summary.cgroups.iter().find(|c| c.cgroup_id == cgroup_id) {
        // The key/value block (night-frontier-Z13 stage 5b): pooled
        // rows composed with the into-twin formatters — byte for
        // byte the rows format! carried, minus the owned Strings
        // (the label's write twin, the byte and count ladders'
        // into-forms, and the em-dash rate's writer). The into-twin
        // family existed for the ranked frame; the focus block is
        // its next consumer.
        let mut row = pooled_line();
        row.push_str("  process   ");
        super::detail::write_label_with_count(identity, conns, cgroup_id, &mut row);
        lines.push(row);
        // The parens figures ride the count ladder (NIGHT-improve-51,
        // the mitigate-1 audit's finding A): the per-poll packet
        // deltas are display figures, and a raw u64 explodes the row
        // the way the census line did before engrave-7 — the byte
        // sibling renders in 6 columns, the raw packet count at a
        // 60s/148.8Mpps interval is 9 digits. The ladder keeps every
        // small figure EXACT ("(5)", the fresh-frame shape) and
        // compacts only where the raw figure stops being readable.
        let mut row = pooled_line();
        row.push_str("  download  ");
        format_bytes_into(c.ingress_bytes, &mut row);
        row.push_str(" (");
        format_count_into(c.ingress_packets, &mut row);
        row.push(')');
        lines.push(row);
        let mut row = pooled_line();
        row.push_str("  upload    ");
        format_bytes_into(c.bytes, &mut row);
        row.push_str(" (");
        format_count_into(c.packets, &mut row);
        row.push(')');
        lines.push(row);
        let mut row = pooled_line();
        row.push_str("  rate      ");
        super::pool::write_rate_or_dash(
            &mut row,
            rate_bps(c.ingress_bytes.saturating_add(c.bytes), span),
        );
        lines.push(row);
        let mut row = pooled_line();
        row.push_str("  lifetime  ");
        // Both lifetime counters (improve-13 precision): the ingress
        // map's cumulative download + the egress map's cumulative
        // upload — one horizon, since attach. The old sum mixed a
        // per-poll download delta in, so the row shrank frame over
        // frame on a 1s refresh. Saturating (NIGHT-boost-16): the
        // two lifetime legs are kernel u64 counters — their sum
        // must read as saturation, not panic or wrap.
        format_bytes_into(
            c.ingress_total_bytes.saturating_add(c.total_bytes),
            &mut row,
        );
        lines.push(row);

        // EAGLE EYES V2 (NIGHT-improve-1a): the baseline row joins
        // the key/value block after `lifetime`. Rendered from the
        // LANE, not this frame's summary — a quiet frame (no observer
        // delta this second) still renders the ring's last eight
        // seconds of delivered shape, and a lens that holds no state
        // for this cgroup renders nothing (the absent-lens contract,
        // same as the status JSON's rate_ring field).
        render_focus_row(lines, baseline, cgroup_id);

        // Full eagle-eyes view for the focused cgroup: every
        // socket-holding process, each of its displayable endpoints
        // an indented child line of a two-level tree (NIGHT-boost-21,
        // uncapped — the single-cgroup view exists precisely to
        // answer "who exactly") — except when the terminal cannot
        // hold them: the cap counts one honest "more hidden" note
        // (NIGHT-boost-14 adaptive compact), and degenerate heights
        // drop the block entirely. night-netrunner-4: --deep gains
        // every endpoint line its deep suffix — TCP the rtt ± jitter
        // and retrans share, UDP the [encrypted/quic] tag, raw the
        // [no l4 truth] one (the focus view is where an operator
        // dissects one app; it is where the full family belongs).
        // night-frontier-Z13 stage 5a: the tree composes into the
        // retained FOCUS_TREE scratch (push_focus_tree) — the fresh
        // Vec per frame and every owned format! row are gone, the
        // room law runs inside the scratch borrow, and every dropped
        // row hands its buffer back to the pool.
        let room = geo.height.saturating_sub(FOCUS_CHROME);
        super::detail_push::push_focus_tree(lines, conns, cgroup_id, span, deep, room);
    } else {
        let mut row = pooled_line();
        {
            use std::fmt::Write as _;
            let _ = write!(row, "  no traffic for cg:{cgroup_id} since last check");
        }
        lines.push(row);
        // The baseline row rides the quiet branch too (EAGLE EYES
        // V2): the ring lens is independent of the observer poll —
        // eight seconds of delivered shape survive a frame the
        // observer saw nothing in.
        render_focus_row(lines, baseline, cgroup_id);
    }

    // The pin (NIGHT-boost-14): blank padding absorbs the middle, the
    // footer block sits near the bottom of the terminal — never
    // floating up with the last detail line. NIGHT-engrave-2: the
    // status line (the relocated legend) joins above the copyright.
    // NIGHT-engrave-3: the owner's gap above the copyright — one
    // blank line of air, the build stamp its own quiet paragraph —
    // and the uptime line (NIGHT-boost-17) stays the frame's last row.
    let footer_len = 5;
    while lines.len() + footer_len < geo.height {
        // The pad rows pop the pool (stage 5b): same blank-row law
        // as the breathing gap.
        lines.push(pooled_line());
    }
    if lines.len() + footer_len <= geo.height {
        lines.push(pooled_line());
        // The status line rides its into-twin (night-frontier-Z11,
        // the footer's ladder — the focus frame is its next
        // consumer): the realtime figure writes via write!, the
        // theme name is a &'static str, no owned String.
        let mut row = pooled_line();
        status_line_into(interval, &mut row);
        lines.push(row);
        lines.push(pooled_line());
        // night-frontier-Z13 stage 4b: the engraving rides its static
        // seat now — the row is pooled and the push_str pair reads the
        // &'static str (the format!'s owned String and the brand's
        // wrap were the two heap events this line paid per frame).
        let mut line = pooled_line();
        line.push_str("  ");
        line.push_str(signature_footer());
        lines.push(line);
        // The uptime row composes in place (stage 5b): the grey wrap
        // is the open/reset pair around the SAME bytes the format!
        // chain carried, painted onto the pooled row — the owned
        // format!/grey pair (three Strings per frame) is gone.
        let mut row = pooled_line();
        row.push_str("  ");
        row.push_str(grey_open());
        row.push_str("uptime ");
        format_uptime_into(uptime, &mut row);
        row.push_str(reset());
        lines.push(row);
    }
    super::border::wrap(lines, full_width);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ebpf::identity::ProcessIdentity;
    use crate::ebpf::loader::CgroupDelta;

    /// improve-13 precision pin (ported from the observe-filtered
    /// tests): the lifetime row sums the two LIFETIME counters,
    /// never a per-poll delta — with delta 5 MB but lifetime ingress
    /// 900 MB, the row must read the lifetime figure.
    #[test]
    fn focus_lifetime_uses_lifetime_counters() {
        let mut identity = IdentityMap::new();
        identity.insert(ProcessIdentity {
            cgroup_id: 7001,
            uid: 1000,
            comm: "brave".to_string(),
        });
        let summary = CounterSummary {
            total_packets: 5,
            total_bytes: 10_000_000,
            total_ingress_packets: 50,
            total_ingress_bytes: 5_000_000,
            cgroups: vec![CgroupDelta {
                cgroup_id: 7001,
                packets: 5,
                bytes: 10_000_000,
                total_bytes: 90_000_000,
                ingress_packets: 50,
                ingress_bytes: 5_000_000,
                ingress_total_bytes: 900_000_000,
            }],
        };
        let mut lines = Vec::new();
        render_eagle_focus(
            &mut lines,
            &summary,
            &identity,
            None,
            &BaselineLane::new(),
            7001,
            Duration::from_secs(1),
            Duration::from_secs(1),
            Duration::from_secs(70),
            FrameGeometry {
                width: 80,
                height: 24,
            },
            false,
        );
        let joined = lines.join("\n");
        // lifetime = 900 MB (dl lifetime) + 90 MB (ul lifetime) — the
        // mixed-horizon "5 MB + 90 MB" figure must not appear.
        assert!(
            joined.contains("lifetime  990.0 MB"),
            "lifetime sums both lifetime counters: {joined}"
        );
        // NIGHT-engrave-12: the centered title — the frame composes
        // at 78 cols, the 36-col core flanked by 19 dashes a side.
        assert!(
            joined.starts_with(&format!(
                " \u{256d}{} zelynic eagle-eyes — cg:7001 (brave) ",
                "─".repeat(19)
            )),
            "the rounded top border names the focused target, inset \
             column first, core centered (NIGHT-engrave-8 + engrave-12): {joined}"
        );
    }

    /// NIGHT-improve-51 (the mitigate-1 audit's finding A): the
    /// per-direction packet figures ride the count ladder — the
    /// engrave-7 census hardening's one missed surface. The raw
    /// eight-hour figure (2,244,843) renders "2.2M" beside its
    /// six-column byte sibling, and small figures stay EXACT (the
    /// fresh-frame "(50)" / "(5)" shape the row always printed).
    #[test]
    fn focus_packet_figures_ride_the_count_ladder() {
        let mut identity = IdentityMap::new();
        identity.insert(ProcessIdentity {
            cgroup_id: 7001,
            uid: 1000,
            comm: "brave".to_string(),
        });
        let summary = CounterSummary {
            total_packets: 2_244_843,
            total_bytes: 10_000_000,
            total_ingress_packets: 2_244_843,
            total_ingress_bytes: 5_000_000,
            cgroups: vec![CgroupDelta {
                cgroup_id: 7001,
                packets: 2_244_843,
                bytes: 10_000_000,
                total_bytes: 90_000_000,
                ingress_packets: 2_244_843,
                ingress_bytes: 5_000_000,
                ingress_total_bytes: 900_000_000,
            }],
        };
        let mut lines = Vec::new();
        render_eagle_focus(
            &mut lines,
            &summary,
            &identity,
            None,
            &BaselineLane::new(),
            7001,
            Duration::from_secs(1),
            Duration::from_secs(1),
            Duration::from_secs(70),
            FrameGeometry {
                width: 80,
                height: 24,
            },
            false,
        );
        let joined = lines.join("\n");
        assert!(
            joined.contains("download  5.0 MB (2.2M)"),
            "the exploded packet delta compacts beside its byte \
             sibling: {joined}"
        );
        assert!(
            joined.contains("upload    10.0 MB (2.2M)"),
            "both directions ride the ladder: {joined}"
        );
        assert!(
            !joined.contains("(2244843)"),
            "the raw figure must not appear anywhere: {joined}"
        );
    }

    /// The fresh-frame shape is unchanged: small packet deltas stay
    /// exact and unpunctuated — the ladder compacts only where the
    /// raw figure stops being readable at a glance (the engrave-7
    /// contract, carried to this surface).
    #[test]
    fn focus_small_packet_figures_stay_exact() {
        let mut identity = IdentityMap::new();
        identity.insert(ProcessIdentity {
            cgroup_id: 7002,
            uid: 1000,
            comm: "curl".to_string(),
        });
        let summary = CounterSummary {
            total_packets: 7,
            total_bytes: 900,
            total_ingress_packets: 50,
            total_ingress_bytes: 500,
            cgroups: vec![CgroupDelta {
                cgroup_id: 7002,
                packets: 7,
                bytes: 900,
                total_bytes: 900,
                ingress_packets: 50,
                ingress_bytes: 500,
                ingress_total_bytes: 500,
            }],
        };
        let mut lines = Vec::new();
        render_eagle_focus(
            &mut lines,
            &summary,
            &identity,
            None,
            &BaselineLane::new(),
            7002,
            Duration::from_secs(1),
            Duration::from_secs(1),
            Duration::from_secs(70),
            FrameGeometry {
                width: 80,
                height: 24,
            },
            false,
        );
        let joined = lines.join("\n");
        assert!(
            joined.contains("download  500 B (50)"),
            "small deltas stay exact: {joined}"
        );
        assert!(
            joined.contains("upload    900 B (7)"),
            "the upload mirror stays exact: {joined}"
        );
    }

    /// Idle focus frame: a cgroup with no traffic yet renders the
    /// title + the honest no-traffic note, the pinned footer last
    /// (NIGHT-boost-14: gap under the title, copyright near the
    /// bottom, frame pinned to the probed height; NIGHT-boost-17:
    /// the uptime line below the copyright, the frame's last row).
    #[test]
    fn focus_without_traffic_says_so() {
        let mut lines = Vec::new();
        render_eagle_focus(
            &mut lines,
            &CounterSummary::default(),
            &IdentityMap::new(),
            None,
            &BaselineLane::new(),
            73386,
            Duration::from_secs(1),
            Duration::from_secs(1),
            Duration::from_secs(70),
            FrameGeometry {
                width: 80,
                height: 24,
            },
            false,
        );
        assert_eq!(lines.len(), 24, "pinned frame spans the terminal height");
        // NIGHT-engrave-12: the centered title — the 29-col core
        // flanked by 22 dashes left, 23 right (floor left, remainder
        // right, the `{:^}` convention), inset column first.
        assert!(lines[0].starts_with(&format!(
            " \u{256d}{} zelynic eagle-eyes — cg:73386 ",
            "─".repeat(22)
        )));
        assert!(
            !lines[0].contains("t theme"),
            "engrave-3: the focus title carries no key hint: {}",
            lines[0]
        );
        assert_eq!(
            lines[1],
            format!(" │{}│", " ".repeat(76)),
            "breathing gap under the title, railed (engrave-8 inset)"
        );
        assert!(lines.iter().any(|l| l.contains("no traffic for cg:73386")));
        assert_eq!(
            lines[19],
            " │  1s realtime - theme netrunner - q quit - t theme - ↑↓ scroll - ←→ section │"
                .to_string(),
            "status line above the focus copyright (NIGHT-engrave-2, \
             engrave-8 inset): {}",
            lines[19]
        );
        assert_eq!(
            lines[20],
            format!(" │{}│", " ".repeat(76)),
            "the owner's engrave-3 gap above the copyright (engrave-8 \
             inset): {}",
            lines[20]
        );
        assert!(
            lines[21].starts_with(" │  v") && lines[21].contains(") by rezky_nightky (oxyzenQ)"),
            "copyright is the simplified build stamp (NIGHT-boost-19): {}",
            lines[21]
        );
        assert!(
            lines[22].starts_with(" │  uptime 1m:10s"),
            "uptime below the focus footer (boost-17): {}",
            lines[22]
        );
        assert_eq!(
            lines[23],
            format!(" ╰{}╯", "─".repeat(76)),
            "the closing border row floors the focus frame (NIGHT-boost-20, \
             engrave-8 inset)"
        );
    }
}
