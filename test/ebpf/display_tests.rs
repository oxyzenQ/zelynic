// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Unit pins for the status display surface — kept in the repo's
//! single test/ tree (NIGHT-hunt-17, cosmostrix Pattern C) and
//! #[path]-wired from display.rs. The NIGHT-engrave-5 pins hold the
//! eagle-eyes style match (lowercase headers, the line builders'
//! wording and order), the improve-13 one-metric-per-cell contract,
//! and the clean/stale branch chrome — no stdout capture needed.
//! The --print-json contract pins live in display_json_tests.rs
//! with the display_json module (the charger-core-3b split).

use super::super::display_lines::format_duration_compact;
use super::*;

/// improve-13 style pin: the human table's ALLOWED/DROPPED cells carry
/// ONE metric (bytes) — the per-cell packing "421 (1.4 MB)" is
/// retired; packet counts stay in `--print-json`. A missing direction
/// policy renders the em dash, never a zero.
#[test]
fn status_cells_one_metric_per_cell() {
    let d = DisplayData {
        window: None,
        download: BracketPair::UNSET,
        upload: BracketPair::UNSET,
        cgroup_id: 73386,
        dl_bps: Some(100_000),
        ul_bps: Some(0),
        dl_per_socket: false,
        ul_per_socket: false,
        packets_allowed: 421,
        packets_dropped: 3,
        bytes_allowed: 1_400_000,
        bytes_dropped: 5_200,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
    };
    let (label, dl, ul, allowed, dropped) = status_cells(&d, &IdentityMap::new(), None);
    // night-frontier hardening: the fixture row carries no identity,
    // so the table marks it — a bare cg: id reads like a healthy
    // limit, the ghost-row lie the live session caught.
    assert_eq!(label, "cg:73386 (no live member)");
    assert_eq!(dl, "100.0 KB/s");
    assert_eq!(ul, "BLOCKED");
    assert_eq!(allowed, "1.4 MB");
    assert_eq!(dropped, "5.2 KB");
    assert!(
        !allowed.contains('(') && !dropped.contains('('),
        "one metric per cell: {allowed} / {dropped}"
    );

    // charger-core-3b: the per-socket marker rides the RATE cells
    // (the number names a per-connection budget, not the cgroup
    // cap) and never the byte cells.
    let per_socket_row = DisplayData {
        window: None,
        download: BracketPair::UNSET,
        upload: BracketPair::UNSET,
        cgroup_id: 73400,
        dl_bps: Some(500_000),
        ul_bps: Some(500_000),
        dl_per_socket: true,
        ul_per_socket: true,
        packets_allowed: 10,
        packets_dropped: 2,
        bytes_allowed: 5_000,
        bytes_dropped: 1_000,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
    };
    let (_, dl, ul, allowed, dropped) = status_cells(&per_socket_row, &IdentityMap::new(), None);
    assert_eq!(dl, "500.0 KB/s /socket");
    assert_eq!(ul, "500.0 KB/s /socket");
    assert_eq!(allowed, "5.0 KB");
    assert_eq!(dropped, "1.0 KB");

    // One-direction limit: the other side is an em dash, not a number.
    let one_sided = DisplayData {
        window: None,
        download: BracketPair::UNSET,
        upload: BracketPair::UNSET,
        cgroup_id: 73390,
        dl_bps: None,
        ul_bps: Some(1_000_000),
        dl_per_socket: false,
        ul_per_socket: false,
        packets_allowed: 0,
        packets_dropped: 0,
        bytes_allowed: 0,
        bytes_dropped: 0,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
    };
    let (_, dl, ul, allowed, dropped) = status_cells(&one_sided, &IdentityMap::new(), None);
    assert_eq!(dl, "—");
    assert_eq!(ul, "1.0 MB/s");
    assert_eq!(allowed, "0 B");
    assert_eq!(dropped, "0 B");
}

/// NIGHT-hunt-Z7 (the owner's `-d 100.51kb` find): the rate cells
/// render through the EXACT twin — a configured 100,510 B/s reads
/// "100.51 KB/s", never the one-decimal "100.5 KB/s" that hid 10
/// B/s of the typed number. The measured ALLOWED/DROPPED cells keep
/// their one-decimal twin (running counters, the approximate display
/// they always carried) — the split is config-exact vs
/// measured-approximate, one rule, both sides.
#[test]
fn status_rate_cells_render_configured_rates_exactly() {
    let d = DisplayData {
        window: None,
        download: BracketPair::UNSET,
        upload: BracketPair::UNSET,
        cgroup_id: 70896,
        dl_bps: Some(100_510),
        ul_bps: Some(50_000),
        dl_per_socket: false,
        ul_per_socket: false,
        packets_allowed: 0,
        packets_dropped: 0,
        bytes_allowed: 0,
        bytes_dropped: 0,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
    };
    let (_, dl, ul, allowed, dropped) = status_cells(&d, &IdentityMap::new(), None);
    assert_eq!(dl, "100.51 KB/s", "the typed rate survives the table");
    assert_eq!(ul, "50.0 KB/s", "a round rate keeps the family shape");
    assert_eq!(allowed, "0 B");
    assert_eq!(dropped, "0 B");
}

// ── night-spark-4 (schema v26): the CE ledger's subordinate line ──────

/// The CE Marked line renders the marking lane's own volume, the
/// window family's indent — and stays SILENT on a row that never
/// marked (absence is silence, never a zero: the dormant-watchdog
/// precedent).
#[test]
fn ce_marked_line_renders_only_when_traffic_was_marked() {
    let marked = DisplayData {
        window: None,
        download: BracketPair::UNSET,
        upload: BracketPair::UNSET,
        cgroup_id: 73386,
        dl_bps: Some(100_000),
        ul_bps: None,
        dl_per_socket: false,
        ul_per_socket: false,
        packets_allowed: 50,
        packets_dropped: 3,
        bytes_allowed: 50_000,
        bytes_dropped: 3_000,
        ce_marked_packets: 12,
        ce_marked_bytes: 17_432,
        bytes_saved_by_edt: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
    };
    assert_eq!(
        ce_marked_line(&marked).unwrap(),
        "    CE Marked: 12 packets (17.4 KB) — a drop prevented (ECN delivered it)"
    );

    let quiet = DisplayData {
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
        ..marked
    };
    assert!(ce_marked_line(&quiet).is_none());
}

// ── NIGHT-engrave-5: the eagle-eyes style match pins ──────────────────
// The owner's audit: `sudo zelynic status` did not match the
// eagle-eyes style — uppercase headers, a plain separator, bare
// prose lines. These pins hold the corrected contract through the
// extracted pure builders (mono in the piped test environment — the
// color tier pins live in test/output/color_tests.rs).

/// Both report tables' headers are lowercase — the eagle-eyes table
/// contract (engrave-1 lowercased the monitor's titles; engrave-5
/// caught status and list-apps as the uppercase holdouts). No
/// ASCII uppercase letter may appear in either header row.
#[test]
fn report_table_headers_are_lowercase() {
    let status_header = status_header_line(&[10, 10, 8, 8, 8]);
    for title in ["cgroup", "download", "upload", "allowed", "dropped"] {
        assert!(
            status_header.contains(title),
            "the status header must carry '{title}', got: {status_header}"
        );
    }
    assert!(
        !status_header.chars().any(|c: char| c.is_ascii_uppercase()),
        "no uppercase carriers on the status header, got: {status_header}"
    );

    let list_header = list_apps_header_line(&[30, 7, 8, 10, 8]);
    for title in ["process", "procs", "sockets", "cgroup id", "uid"] {
        assert!(
            list_header.contains(title),
            "the list-apps header must carry '{title}', got: {list_header}"
        );
    }
    assert!(
        !list_header.chars().any(|c: char| c.is_ascii_uppercase()),
        "no uppercase carriers on the list-apps header, got: {list_header}"
    );
}

/// The header row starts at the two-column gutter every eagle-eyes
/// frame line shares, and the numeric titles right-align over their
/// columns (the same `{:>}` contract the monitor's header carries).
#[test]
fn status_header_aligns_over_its_columns() {
    let line = status_header_line(&[10, 12, 10, 10, 10]);
    assert!(
        line.starts_with("  cgroup"),
        "the label title leads at the gutter, got: {line:?}"
    );
    // download right-aligned in a 12-wide column: 4 spaces of padding.
    assert!(
        line.contains("     download"),
        "numeric titles right-align over their columns, got: {line:?}"
    );
}

/// One data row: the label leads at the gutter, the cells follow in
/// order, and the row composes to the shared format (the green tier
/// wrap is the color layer's business — mono here, pinned there).
#[test]
fn status_row_composes_the_shared_shape() {
    let row = (
        "brave".to_string(),
        "100.0 KB/s".to_string(),
        "1.0 MB/s".to_string(),
        "1.4 MB".to_string(),
        "5.2 KB".to_string(),
    );
    let line = status_row_line("brave", &row, &[10, 12, 10, 10, 10]);
    assert!(line.starts_with("  brave"), "label first, got: {line:?}");
    for cell in [&row.1, &row.2, &row.3, &row.4] {
        assert!(
            line.contains(cell.as_str()),
            "cell {cell} present, got: {line:?}"
        );
    }
}

/// The watchdog prose: lowercase, grey-family wording while armed,
/// the expired verdict names the dead state plainly.
#[test]
fn watchdog_wording_is_the_engrave5_contract() {
    assert_eq!(
        watchdog_line(Some(30)),
        "  watchdog: 30s remaining",
        "armed wording, got: {}",
        watchdog_line(Some(30))
    );
    assert_eq!(
        watchdog_line(None),
        "  watchdog: expired (bpf is no-op)",
        "expired wording, got: {}",
        watchdog_line(None)
    );
}

/// The census line: lowercase, subordinate family.
#[test]
fn active_limits_wording_is_lowercase() {
    assert_eq!(
        active_limits_line(2, 1),
        "  active limits: 2 dl, 1 ul",
        "census wording, got: {}",
        active_limits_line(2, 1)
    );
}

/// The branch frames carry the flagship chrome in the owner's
/// NIGHT-private-research-3 compact order: title bar, the story
/// line(s), stamp — the engrave-5 breathing gaps retired with the
/// rest of the report-surface fillers (the more-compact-and-simple
/// directive). night-focus-2 (the box-close pass): the frame CLOSES
/// — title, story, stamp, the `╰─╯` rail. The clean state's single
/// line names the verdict; the stale state carries the warn finding
/// and the suggestion-white command.
#[test]
fn status_branch_frames_carry_the_flagship_chrome() {
    for (name, lines, story_rows) in [
        ("clean", status_clean_lines(60), 1usize),
        ("stale", status_stale_lines(60), 2),
    ] {
        assert_eq!(
            lines.len(),
            story_rows + 3,
            "{name}: title + {story_rows} story + stamp + the closing rail, zero filler, got {} lines",
            lines.len()
        );
        // NIGHT-engrave-12: the centered title — the status bar
        // composes at the raw width (no frame_width inset here),
        // (60 - 4 - 14) / 2 = 21 flank dashes a side.
        assert!(
            lines[0].starts_with(&format!("╭{} zelynic status ", "─".repeat(21))),
            "{name}: the centered eagle title bar opens the frame, got: {}",
            lines[0]
        );
        assert!(
            !lines.iter().any(|l| l.is_empty()),
            "{name}: the compact frame carries no blank filler lines"
        );
        assert!(
            lines[lines.len() - 2].contains("by rezky_nightky (oxyzenQ)"),
            "{name}: the signature stamp rides above the closing rail, got: {}",
            lines[lines.len() - 2]
        );
        assert!(
            lines[lines.len() - 1].starts_with('╰') && lines[lines.len() - 1].ends_with('╯'),
            "{name}: the closing rail closes the frame the title opened (night-focus-2), got: {}",
            lines[lines.len() - 1]
        );
    }

    let clean = status_clean_lines(60);
    assert!(
        clean[1].contains("no active limits"),
        "the clean verdict, got: {}",
        clean[1]
    );

    let stale = status_stale_lines(60);
    assert!(
        stale[1].contains("stale bpf pin files detected"),
        "the stale finding, got: {}",
        stale[1]
    );
    assert!(
        stale[2].contains("'zelynic recover'"),
        "the recovery command, got: {}",
        stale[2]
    );
}

// ── charger-core-3a: the rate_ring JSON contract pins ──────────────

// ── night-during, schema v23: the window lifetime line pins ───────

/// The compact duration renderer (the "(N left)" suffix): one unit,
/// CEILED (night-improve-60, the owner's 5h find — a countdown
/// never understates what remains), sub-minute in seconds so a
/// short trial reads its own countdown; the 4h59m59s pin is the
/// owner's own transcript shape, a `--during 5h` checked seconds
/// after apply that must never read "4h". The night-improve-74 pins
/// are the same law at the tier crossing the owner's 55h transcript
/// walked into: checked seconds after apply the remainder
/// (54h59m57s) sits ABOVE the day tier, so the hours promise reads
/// "3d" — the countdown rounds up into the unit the remainder still
/// holds, it does not keep the unit the flag was spoken in. The
/// boundary itself is pinned both ways: a breath under a day still
/// reads hours, a breath over it reads days.
#[test]
fn format_duration_compact_one_unit_ceiled() {
    const S: u64 = 1_000_000_000;
    const M: u64 = 60 * S;
    const H: u64 = 60 * M;
    const D: u64 = 24 * H;
    const Y: u64 = 365 * D;
    // Exact units read themselves.
    assert_eq!(format_duration_compact(45 * S), "45s");
    assert_eq!(format_duration_compact(47 * M), "47m");
    assert_eq!(format_duration_compact(3 * H), "3h");
    assert_eq!(format_duration_compact(20 * D), "20d");
    assert_eq!(format_duration_compact(5 * Y), "5y");
    // The remainder rounds UP to the unit it still holds: the
    // owner's find (5h minus a breath), the sub-second tail, and
    // the tier's own edge.
    assert_eq!(format_duration_compact(5 * H - S), "5h");
    assert_eq!(format_duration_compact(45 * S + 500_000_000), "46s");
    assert_eq!(format_duration_compact(59 * S + S / 2), "60s");
    // night-improve-74 (the owner's 55h transcript): `--during 55h`
    // applied at 16:21:18 UTC, status read ~3s later — remaining
    // 54h59m57s holds a third day, and the day tier ceils to 3d.
    // The until stamp carried the exact promise (apply + 55h =
    // 2026-10-12 23:21:18 UTC); only the unit crossed. The hours-to-
    // days boundary pinned on both sides so the crossing can never
    // silently move.
    assert_eq!(format_duration_compact(55 * H - 3 * S), "3d");
    assert_eq!(format_duration_compact(D - S), "24h");
    assert_eq!(format_duration_compact(D + H), "2d");
}

/// night-ux-1 (the owner's 200kb-on-Brave session): the counter
/// footer — the allowed / dropped columns' units-and-window line,
/// the --help grammar's NIGHT-dinner-11 contract carried onto the
/// status surface itself. The wording is pinned whole, byte-exact
/// (night-docs-1's two-line shape): the window ("cumulative since
/// apply" — no fabricated apply timestamp), the saver-lane residual
/// (small dropped = the lanes working), and the direction law
/// (ingress burns quota, egress saves it). The old "a dropped share
/// is the rate limiter working" verdict is gone — true but
/// incomplete under the saver lanes.
#[test]
fn counters_footer_names_the_window_the_residual_and_the_direction() {
    use super::counters_footer_lines;
    let lines = counters_footer_lines();
    assert_eq!(lines.len(), 2, "the footer is exactly the two lines");
    assert_eq!(lines[0], "  allowed/dropped: cumulative since apply.");
    assert_eq!(
        lines[1],
        "  small dropped = saver lanes working; ingress burns quota, egress saves it."
    );
}

/// night-frontier hardening: the no-live-member marker is shared by
/// the human table and the JSON document (one truth, both surfaces).
/// A row the walk can vouch for keeps its plain label — the marker
/// rides identity-miss only, never a healthy limit.
#[test]
fn status_label_marks_identity_missed_rows_on_both_surfaces() {
    let d = DisplayData {
        window: None,
        download: BracketPair::UNSET,
        upload: BracketPair::UNSET,
        cgroup_id: 8891,
        dl_bps: Some(300_000),
        ul_bps: Some(300_000),
        dl_per_socket: false,
        ul_per_socket: false,
        packets_allowed: 0,
        packets_dropped: 0,
        bytes_allowed: 0,
        bytes_dropped: 0,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
    };
    let mut identity = IdentityMap::new();
    identity.insert(crate::ebpf::identity::ProcessIdentity {
        cgroup_id: 8891,
        uid: 1000,
        comm: "brave".to_string(),
    });
    let (label, _, _, _, _) = status_cells(&d, &identity, None);
    assert_eq!(
        label, "cg:8891 (brave)",
        "a vouched-for row keeps the plain label, never a marker"
    );
    assert_eq!(
        identity.status_label(14696),
        "cg:14696 (no live member)",
        "the JSON document's own label rides the same helper"
    );
}

// ── night-focus-4 (W4): the policy-name ledger's label law ─────────

/// The ledger word wins when the row carries one — the operator's own
/// word, end to end (the R11/R12 find: the apply line said `sleep`,
/// the status table re-quoted the walk's newest spawn `sudo`). The
/// word branch keeps the ghost-row marker the walk owes.
#[test]
fn status_cells_ledger_word_wins() {
    let d = status_cells_fixture_row(8576);
    let mut identity = IdentityMap::new();
    identity.insert(crate::ebpf::identity::ProcessIdentity {
        cgroup_id: 8576,
        uid: 1000,
        comm: "sudo".to_string(),
    });
    let (label, _, _, _, _) = status_cells(&d, &identity, Some("sleep"));
    assert_eq!(
        label, "cg:8576 (sleep)",
        "the typed word wins over the walk's census pick when a live member exists"
    );
}

/// The word branch with NO live member: the marker still rides — the
/// marker names what the walk owns, never what the word says (the
/// status_label doc's law stands under the word too).
#[test]
fn status_cells_ledger_word_keeps_the_ghost_marker() {
    let d = status_cells_fixture_row(8576);
    let (label, _, _, _, _) = status_cells(&d, &IdentityMap::new(), Some("sleep"));
    assert_eq!(
        label, "cg:8576 (sleep) (no live member)",
        "a worded row outliving its members is marked, never healthy-looking"
    );
}

/// No ledger word (a cg:<id> row, a pre-ledger pin): the walk label
/// keeps its census duty, byte for byte the pre-W4 shape.
#[test]
fn status_cells_absent_ledger_keeps_the_walk_label() {
    let d = status_cells_fixture_row(8576);
    let (label, _, _, _, _) = status_cells(&d, &IdentityMap::new(), None);
    assert_eq!(
        label, "cg:8576 (no live member)",
        "the no-word rows keep the walk law unchanged"
    );
}

/// The DisplayData fixture the label tests share — one cgroup id
/// parameter, the rest the improve-13 row shape.
fn status_cells_fixture_row(cgroup_id: u32) -> DisplayData {
    DisplayData {
        window: None,
        download: BracketPair::UNSET,
        upload: BracketPair::UNSET,
        cgroup_id,
        dl_bps: Some(100_000),
        ul_bps: Some(100_000),
        dl_per_socket: false,
        ul_per_socket: false,
        packets_allowed: 0,
        packets_dropped: 0,
        bytes_allowed: 0,
        bytes_dropped: 0,
        ce_marked_packets: 0,
        ce_marked_bytes: 0,
        bytes_saved_by_edt: 0,
        bytes_saved_by_recwn: 0,
        bytes_saved_by_ecn: 0,
    }
}
