// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Unit pins for the NIGHT-improve-7 monitor terminal contract: the
//! monitor TAKES the pointer while the box runs, and gives it back
//! on exit. Kept in the repo's single test/ tree (NIGHT-hunt-17,
//! cosmostrix Pattern C) and #[path]-wired from src/terminal/mod.rs.
//!
//! This contract SUPERSEDES the NIGHT-strict-1 mouse clause (the
//! strict-1 alt-screen + cursor-restore pins survive unchanged): box
//! mode displays private data — cgroup names, PIDs, remote endpoints
//! — and the owner rule is that none of it is copyable while the
//! monitor runs. Mouse tracking (1000 press/release, 1002 button-drag,
//! 1006 SGR encoding) moves the pointer into the application, so
//! click-drag selects nothing and middle-click paste never lands in
//! the monitor's stdin. These pins make it a CONTRACT instead of an
//! accident, so no future commit can silently hand the pointer back
//! to the terminal:
//!
//! 1. Byte-level pins over `ALT_ENTER` / `ALT_EXIT` — the only DEC
//!    private modes the monitor may ever touch are 1049 (alternate
//!    screen), 25 (cursor visibility), and the mouse-tracking trio
//!    1000/1002/1006, and every mode enabled on enter is restored on
//!    exit.
//! 2. A source-tree scan: any `ESC[?` (DEC private mode) literal that
//!    appears anywhere in `src/` must be one of the five allowed
//!    modes. Adding `ESC[?1003h` (any-motion tracking — a stdin flood
//!    with no extra selection coverage over 1002), `ESC[?1005h` /
//!    `ESC[?1015h` (legacy mouse encodings), `ESC[?1004h` (focus
//!    reporting), or `ESC[?2004h` (bracketed paste) anywhere in the
//!    shipped source fails this test with the file and mode listed.
//!    NIGHT-hunt-31 extension: the emergency reset contract
//!    (src/term_reset/mod.rs, the `--reset-terminal` rescue) is the
//!    ONE file granted a second mode set — {2026, 2004, 1004, 7,
//!    1003, 1015}, all in the default-RESTORING direction (pinned
//!    in test/terminal/reset_tests.rs: off-default modes only ever
//!    `l`, on-default only ever `h`). The rescue turns foreign apps'
//!    stuck modes back off; the exemption is file-scoped so the
//!    monitor itself can still never touch them.
//! 3. NIGHT-improve-8 selection-guard pins: the guard beat value and
//!    the loop scheduler (`next_beat`) — mouse tracking cannot reach
//!    the terminal's Shift+click bypass, so the loop re-emits the
//!    whole frame on the beat and no selection can outlive it; the
//!    scheduler pins hold the ordering (render outranks guard, the
//!    guard clock never resets on a render, the disabled-guard arm
//!    never guards — the retired pipe fallback's scheduler shape,
//!    kept as the pure function's false domain).
//!
//! Why this matters: dropping the mouse modes would re-expose the
//! monitor's private rows to plain click-drag selection; adding an
//! unlisted mode would take over a terminal capability the monitor
//! does not need; stretching or dropping the guard beat would let a
//! terminal-side Shift+click selection survive long enough to copy.
//! The owner rule is exactly the five modes, no more, no less, and
//! a beat no selection outlives.

use super::{
    ALT_ENTER, ALT_EXIT, Beat, SELECTION_GUARD_BEAT, beat_epoch, beat_epoch_at, next_beat,
};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The exact enter bytes: alternate screen on, cursor hidden, mouse
/// tracking on (1000/1002/1006 — NIGHT-improve-7). Any delta here is a
/// behavior change on every monitor startup and must be a deliberate,
/// reviewed edit.
#[test]
fn alt_enter_bytes_pinned() {
    assert_eq!(
        ALT_ENTER,
        b"\x1b[?1049h\x1b[?25l\x1b[?1000h\x1b[?1002h\x1b[?1006h"
    );
}

/// The exact exit bytes: SGR reset (NIGHT-hunt-31 — the pen state
/// survives the alt-screen switch; without it the user's shell
/// renders in the monitor's last color), mouse tracking off (reverse
/// of the enter), alternate screen off, cursor shown. The exit must
/// restore EVERY mode the enter touched — and the pen the FRAMES
/// touched — a restore mismatch here is how TUIs leave terminals
/// wedged (or, on this contract, leave the pointer captured after
/// exit).
#[test]
fn alt_exit_bytes_pinned() {
    assert_eq!(
        ALT_EXIT,
        b"\x1b[0m\x1b[?1006l\x1b[?1002l\x1b[?1000l\x1b[?1049l\x1b[?25h"
    );
}

/// Extract every DEC private mode number from an escape byte
/// sequence: the digits following each `ESC[?` prefix.
fn dec_private_modes(seq: &[u8]) -> Vec<u32> {
    let mut modes = Vec::new();
    let mut i = 0;
    while i + 2 < seq.len() {
        if seq[i] == 0x1b && seq[i + 1] == b'[' && seq[i + 2] == b'?' {
            let start = i + 3;
            let mut end = start;
            while end < seq.len() && seq[end].is_ascii_digit() {
                end += 1;
            }
            if end > start {
                let digits = std::str::from_utf8(&seq[start..end]).unwrap_or("");
                if let Ok(n) = digits.parse::<u32>() {
                    modes.push(n);
                }
            }
            i = end;
        } else {
            i += 1;
        }
    }
    modes
}

/// The strict mouse contract, byte level: the only DEC private
/// modes in the monitor's enter/exit sequences are 1049, 25, and the
/// mouse-tracking trio 1000/1002/1006 (the NIGHT-hunt-31 SGR reset
/// prefix is not a DEC private mode). Any-motion 1003 (stdin flood,
/// no extra selection coverage), legacy encodings 1005/1015, focus
/// 1004, and bracketed paste 2004 are all absent — the monitor takes
/// EXACTLY the pointer, nothing more.
#[test]
fn monitor_takes_pointer_and_fully_restores() {
    for seq in [ALT_ENTER, ALT_EXIT] {
        let modes = dec_private_modes(seq);
        assert!(
            modes
                .iter()
                .all(|m| matches!(m, 1049 | 25 | 1000 | 1002 | 1006)),
            "unexpected DEC private mode(s) {modes:?} in monitor sequence — \
             the NIGHT-improve-7 contract allows only 1049, 25, 1000, 1002, \
             and 1006"
        );
    }
    // And the full restore: every mode the enter enabled is undone,
    // and the SGR pen the frames touched is reset (NIGHT-hunt-31).
    assert!(ALT_EXIT.starts_with(b"\x1b[0m"));
    assert!(ALT_EXIT.windows(8).any(|w| w == b"\x1b[?1049l"));
    assert!(ALT_EXIT.windows(6).any(|w| w == b"\x1b[?25h"));
    assert!(ALT_EXIT.windows(8).any(|w| w == b"\x1b[?1000l"));
    assert!(ALT_EXIT.windows(8).any(|w| w == b"\x1b[?1002l"));
    assert!(ALT_EXIT.windows(8).any(|w| w == b"\x1b[?1006l"));
}

/// Source-tree scan: no DEC private mode outside the sanctioned sets
/// may appear as a literal in any `src/**/*.rs` file. The MONITOR
/// set is {1049, 25, 1000, 1002, 1006} everywhere; the
/// NIGHT-hunt-31 RESET set {2026, 2004, 1004, 7, 1003, 1015} is
/// honored only inside `src/term_reset/mod.rs` — the `--reset-terminal`
/// rescue's default-restoring directions (see the module docs and
/// test/terminal/reset_tests.rs for the direction pin).
/// The scan looks for
/// the six-character source text `\x1b[?` (backslash-x-1-b-lb-question
/// — how a raw escape literal is spelled in Rust source), then reads
/// the digits that follow. Comments that merely NAME a mode in prose
/// (e.g. "ESC[?1000h") do not trip this pin; only real byte-sequence
/// literals do. The needle comparison is byte-level on purpose: a
/// `&str` slice would panic on a backslash in prose that happens to
/// sit a few bytes before a multi-byte character (NIGHT-hunt-30 —
/// src/ebpf/embedded.rs's doc comment quoting its `"ZELF-30" + NUL`
/// magic next to an em-dash hit exactly that).
#[test]
fn source_tree_has_only_sanctioned_dec_modes() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let src = manifest.join("src");
    let mut offenders: Vec<String> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![src];

    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                scan_source_file(&path, &mut offenders);
            }
        }
    }

    assert!(
        offenders.is_empty(),
        "NIGHT-improve-7 violation: non-sanctioned DEC private mode \
         literal(s) found in src/ (the monitor's terminal takeover is \
         exactly {{1049, 25, 1000, 1002, 1006}} — anything else grabs a \
         capability the monitor does not need, or re-exposes the box \
         to selection; the NIGHT-hunt-31 reset set {{2026, 2004, 1004, \
         7, 1003, 1015}} is honored ONLY in src/term_reset/mod.rs, and \
         only in the default-restoring direction):\n  {}",
        offenders.join("\n  ")
    );
}

/// Scan one source file for `\x1b[?NNNN` literals and record any mode
/// outside the sanctioned sets as an offender string
/// "file:line: mode NNNN". The monitor set applies everywhere; the
/// reset set (default-restoring directions only) applies only to
/// `src/term_reset/mod.rs` (NIGHT-hunt-31).
fn scan_source_file(path: &Path, offenders: &mut Vec<String>) {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return,
    };
    // The file-scoped reset exemption: the emergency reset contract
    // is the one place the extra modes may live (and its direction
    // contract is separately pinned in test/terminal/reset_tests.rs).
    let is_reset_contract = path.ends_with("term_reset/mod.rs");
    let needle = "\\x1b[?";
    let bytes = text.as_bytes();
    let mut line = 1usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if bytes[i] == b'\\'
            && i + needle.len() <= bytes.len()
            && &bytes[i..i + needle.len()] == needle.as_bytes()
        {
            let start = i + needle.len();
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end > start {
                let mode: u32 = text[start..end].parse().unwrap_or(0);
                let monitor_ok = matches!(mode, 1049 | 25 | 1000 | 1002 | 1006);
                let reset_ok =
                    is_reset_contract && matches!(mode, 2026 | 2004 | 1004 | 7 | 1003 | 1015);
                if !monitor_ok && !reset_ok {
                    offenders.push(format!(
                        "{}:{}: mode {}",
                        path.strip_prefix(env!("CARGO_MANIFEST_DIR"))
                            .unwrap_or(path)
                            .display(),
                        line,
                        mode
                    ));
                }
            }
            i = end;
        } else {
            i += 1;
        }
    }
}

/// NIGHT-improve-8: the selection-guard beat value is the contract —
/// "no selection outlives one beat" is only as strong as the beat
/// is short. 100 ms sits under the fastest deliberate human
/// select-then-copy round trip (double-click plus an immediate
/// Ctrl+Shift+C lands around 200 ms) while costing one whole-frame
/// rewrite per beat (~1.4 KB on the classic 80x24 frame).
#[test]
fn selection_guard_beat_pinned() {
    assert_eq!(SELECTION_GUARD_BEAT, Duration::from_millis(100));
}

/// The loop scheduler contract (NIGHT-improve-8): a due render
/// outranks a due guard (fresh content also clears the
/// selection outright), the guard fires on its own clock between
/// renders (a diff-only render never resets it — unchanged rows
/// stay selectable, the hole the guard closes), and the non-TTY
/// fallback never guards (a pipe has no selection machinery; the
/// beats would only flood it).
///
/// NIGHT-boost-14 resize pin: a geometry change forces a Render
/// beat mid-interval — the layout adapts within one 50ms wake,
/// never at the next refresh tick (up to 60s at `--interval 60`).
#[test]
fn next_beat_orders_render_guard_sleep() {
    let refresh = Duration::from_secs(1);
    let now = Instant::now();

    // Fresh loop: the first frame is due immediately.
    assert!(matches!(
        next_beat(
            now - refresh - Duration::from_millis(1),
            now,
            refresh,
            true,
            false
        ),
        Beat::Render
    ));

    // Mid-interval, beat not yet due: sleep.
    assert!(matches!(
        next_beat(
            now - Duration::from_millis(500),
            now - SELECTION_GUARD_BEAT + Duration::from_millis(20),
            refresh,
            true,
            false
        ),
        Beat::Sleep
    ));

    // Mid-interval, beat due: guard.
    assert!(matches!(
        next_beat(
            now - Duration::from_millis(500),
            now - SELECTION_GUARD_BEAT,
            refresh,
            true,
            false
        ),
        Beat::Guard
    ));

    // Both due: render wins.
    assert!(matches!(
        next_beat(
            now - refresh,
            now - SELECTION_GUARD_BEAT - Duration::from_millis(50),
            refresh,
            true,
            false
        ),
        Beat::Render
    ));

    // Non-TTY fallback: the guard clock can be far past due and
    // the beat still never fires.
    assert!(matches!(
        next_beat(
            now - Duration::from_millis(500),
            now - Duration::from_secs(10),
            refresh,
            false,
            false
        ),
        Beat::Sleep
    ));

    // NIGHT-boost-14: a resize mid-interval renders IMMEDIATELY —
    // at every guard value (the geometry probe is loop-level and
    // size-blind; the false arm is the retired pipe fallback's
    // scheduler shape the pure function still owns).
    assert!(matches!(
        next_beat(
            now - Duration::from_millis(500),
            now - SELECTION_GUARD_BEAT + Duration::from_millis(20),
            refresh,
            true,
            true
        ),
        Beat::Render
    ));
    assert!(matches!(
        next_beat(now - Duration::from_millis(500), now, refresh, false, true),
        Beat::Render
    ));
}

/// The q-only quit contract (NIGHT-hunt-16, pinned as a byte-level
/// decision by NIGHT-boost-14 at the owner's "make sure only shortkey
/// 'q' for quit" directive): 'q' leading the drained chunk quits;
/// uppercase, Ctrl+C, standalone ESC, every escape-sequence head
/// (arrow, mouse SGR, scroll wheel), and 'q' buried inside a chunk
/// do not.
#[test]
fn quit_is_q_first_byte_only() {
    use super::quit_from_chunk;

    // The one quit byte.
    assert!(quit_from_chunk(b"q"));
    assert!(quit_from_chunk(b"quit"));
    // Uppercase is a different key.
    assert!(!quit_from_chunk(b"Q"));
    // Ctrl+C (0x03) and ESC (0x1b): drained, never quit.
    assert!(!quit_from_chunk(&[0x03]));
    assert!(!quit_from_chunk(&[0x1b]));
    // Escape-sequence heads: arrows, SGR mouse, scroll.
    assert!(!quit_from_chunk(b"\x1b[A"));
    assert!(!quit_from_chunk(b"\x1b[<0;10;10M"));
    assert!(!quit_from_chunk(b"\x1b[64;1;1;64;1;1"));
    // 'q' inside an escape sequence body is not a quit — the head
    // byte speaks, not the tail.
    assert!(!quit_from_chunk(b"\x1bq"));
    // Empty chunk: nothing drained, nothing quit.
    assert!(!quit_from_chunk(b""));
}

/// The theme-key routing (NIGHT-boost-18; `T` retired by
/// NIGHT-engrave-2): 't' cycles forward on the same first-byte-only
/// contract as the quit decision — a 't' riding inside a mouse SGR
/// payload or an escape body never cycles anything, and every other
/// byte (the retired uppercase twin included) stays inert.
/// 'q' still wins the routing (the quit decision delegates through
/// the pinned quit_from_chunk primitive). night-improve-58: the
/// four arrows are the scroll contract now (their own pin below) —
/// the standalone ESC and every non-arrow sequence stay inert here.
#[test]
fn theme_keys_route_first_byte_only() {
    use super::{InputAction, input_action_from_chunk};

    // The one cycle key.
    assert_eq!(input_action_from_chunk(b"t"), InputAction::ThemeNext);
    // The quit key still routes as quit.
    assert_eq!(input_action_from_chunk(b"q"), InputAction::Quit);
    assert_eq!(input_action_from_chunk(b"quit"), InputAction::Quit);
    // Everything else is inert: the retired uppercase twin,
    // uppercase-lowercase neighbors, Ctrl+C, standalone ESC.
    assert_eq!(input_action_from_chunk(b"T"), InputAction::None);
    assert_eq!(input_action_from_chunk(b"Q"), InputAction::None);
    assert_eq!(input_action_from_chunk(b"r"), InputAction::None);
    assert_eq!(input_action_from_chunk(&[0x03]), InputAction::None);
    assert_eq!(input_action_from_chunk(&[0x1b]), InputAction::None);
    assert_eq!(input_action_from_chunk(b"\x1b[A"), InputAction::ScrollUp);
    assert_eq!(
        input_action_from_chunk(b"\x1b[<0;10;10M"),
        InputAction::None
    );
    // A 't' inside an escape body is not a cycle — the head byte
    // speaks, not the tail.
    assert_eq!(input_action_from_chunk(b"\x1bt"), InputAction::None);
    // Empty chunk: nothing drained, nothing asked.
    assert_eq!(input_action_from_chunk(b""), InputAction::None);
}

/// The arrow keys, night-improve-58's scroll contract: both
/// spellings (CSI `ESC [ A..D` and the application-keypad SS3
/// `ESC O A..D`) classify as the four actions, and the
/// leading-sequence law keeps everything that merely STARTS like
/// an arrow inert — mouse SGR (`ESC [ <`), OSC replies (`ESC ]`),
/// the parameterized CSI a Shift+Up rides (`ESC [ 1;2A` — its
/// third byte is a digit, not the arrow letter), and a split
/// prefix (`ESC [` alone) that stands for nothing yet. A trailing
/// `q` behind an arrow rides the sequence body's own business —
/// the head speaks, never the tail (the quit law's own shape).
#[test]
fn arrow_keys_classify_both_spellings_and_nothing_else() {
    use super::{InputAction, input_action_from_chunk};

    // The CSI spelling every mainstream terminal sends.
    assert_eq!(input_action_from_chunk(b"\x1b[A"), InputAction::ScrollUp);
    assert_eq!(input_action_from_chunk(b"\x1b[B"), InputAction::ScrollDown);
    assert_eq!(input_action_from_chunk(b"\x1b[C"), InputAction::SectionNext);
    assert_eq!(input_action_from_chunk(b"\x1b[D"), InputAction::SectionPrev);
    // The SS3 spelling (application keypad mode, some muxers).
    assert_eq!(input_action_from_chunk(b"\x1bOA"), InputAction::ScrollUp);
    assert_eq!(input_action_from_chunk(b"\x1bOB"), InputAction::ScrollDown);
    assert_eq!(input_action_from_chunk(b"\x1bOC"), InputAction::SectionNext);
    assert_eq!(input_action_from_chunk(b"\x1bOD"), InputAction::SectionPrev);
    // A key repeat in one drain: the leading sequence speaks.
    assert_eq!(
        input_action_from_chunk(b"\x1b[B\x1b[B"),
        InputAction::ScrollDown
    );
    // The inert near-misses.
    assert_eq!(input_action_from_chunk(b"\x1b["), InputAction::None);
    assert_eq!(input_action_from_chunk(b"\x1b[1;2A"), InputAction::None);
    assert_eq!(
        input_action_from_chunk(b"\x1b[<0;10;10M"),
        InputAction::None
    );
    assert_eq!(
        input_action_from_chunk(b"\x1b]11;rgb:1/2/3\x1b\\"),
        InputAction::None
    );
    // A 'q' riding behind an arrow is the sequence body's own
    // business — the head speaks, never the tail.
    assert_eq!(input_action_from_chunk(b"\x1b[Bq"), InputAction::ScrollDown);
}

// ── the NIGHT-lts-7 beat-epoch floor (the boot-edge panic) ─────────────────

/// The first-render epoch's underflow floor: `now - refresh` panics
/// when `now` is closer to the monotonic epoch than `refresh` — on
/// Linux the monotonic clock starts at BOOT, so a monitor launched by
/// a systemd unit or boot script within one refresh of boot died on
/// line one of the loop. The floor returns `now` instead: the boot
/// edge's first frame waits one refresh (bounded, honest) and the
/// monitor lives. The impossible subtraction is reproducible on any
/// host with a huge refresh — no clock control needed.
#[test]
fn beat_epoch_floors_instead_of_panicking_at_the_monotonic_epoch() {
    let now = Instant::now();
    // The boot-edge shape: a refresh larger than the whole monotonic
    // clock's value cannot be subtracted on ANY host — the old
    // `now - refresh` panicked here.
    assert_eq!(beat_epoch_at(now, Duration::from_secs(u64::MAX)), now);
    // Zero refresh: identity, no floor.
    assert_eq!(beat_epoch_at(now, Duration::ZERO), now);
    // The normal shape: a full refresh behind now, so the first
    // `next_beat` reads a due Render (the render-immediately
    // contract the loop's first frame depends on).
    let epoch = beat_epoch_at(now, Duration::from_secs(1));
    assert!(epoch <= now);
    assert!(epoch.elapsed() >= Duration::from_secs(1));
    // The production wrapper floors on the live clock too (the same
    // contract through the real Instant::now()).
    assert!(beat_epoch(Duration::from_secs(1)) <= Instant::now());
}
