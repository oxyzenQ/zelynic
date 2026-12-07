// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! CLI argv forensics — re-deriving parser state the error lost.
//!
//! A clap error names the rejected token but not the state around
//! it: whether the failing command still had positional slots open,
//! which subcommand the parser was inside when it died. The bridge
//! in `cli/ux.rs` needs both to keep its tips honest
//! (NIGHT-boost-13):
//!
//! - [`escape_hatch_is_honest`] — clap injects the escape-hatch tip
//!   ("to pass '-i' as a value, use '-- -i'") whenever the failing
//!   command merely HAS positionals; it cannot see that the slots
//!   are already full. The owner followed that tip twice
//!   (`zelynic ss brave 550kb -- -i`, `-- -x`) and hit "unexpected
//!   argument" both times — advice that fails when followed. The
//!   probe rebuilds argv with the advised splice and re-parses: the
//!   tip survives only where following it actually parses, the same
//!   proof-before-printing discipline the NIGHT-boost-8 harness
//!   brought to the headline claims.
//! - [`drop_dishonest_escape_hatch`] — the render-side gate that
//!   runs the probe and removes the tip it disproves.
//! - [`seed_forced_color_mode`] (NIGHT-improve-73) — the pre-parse
//!   scan that honors `--color-mode` on the clap error surface: a
//!   usage error exits through `cli::ux::exit_clap_error` BEFORE
//!   `main` seeds the forced capability, so without this scan the
//!   clap-rendered half of an error block ignored `--color-mode 0`
//!   while the ux-rendered half obeyed it — two color laws, one
//!   terminal. The scan is a best-effort mirror of clap's own
//!   assignment (last valid occurrence wins, `--` ends the world);
//!   the authoritative seed still runs in `main` after a successful
//!   parse.
//!
//! Pure functions over `(argv, token)`; a probe result is never
//! dispatched — only its Ok/Err shape is read.

use std::ffi::OsString;

use clap::Parser;
use clap::error::{ContextKind, ContextValue};

use crate::cli::Cli;
use crate::output::{parse_color_mode, set_forced_capability};

/// Indexes (into the full argv) of every argv[1..] occurrence equal
/// to `token`; the binary name at argv[0] never matches by position.
fn token_positions(argv: &[OsString], token: &str) -> Vec<usize> {
    argv.iter()
        .enumerate()
        .skip(1)
        .filter(|(_, arg)| arg.as_os_str() == std::ffi::OsStr::new(token))
        .map(|(i, _)| i)
        .collect()
}

/// Does following the escape-hatch advice actually parse?
///
/// The advice is "splice `--` before the token". The probe rebuilds
/// argv with that exact splice at every occurrence of the token and
/// re-parses: any success means the advice leads somewhere real, so
/// the tip is honest and stays. Only when every splice still fails is
/// the tip a lie — and dropped by the caller.
///
/// A token clap REPORTS but argv does not contain verbatim (a short
/// cluster like `-vi` reports `-i`; `--flag=value` reports the flag
/// part) is unprovable either way, so the probe declines to judge
/// and reports honest — matching the bridge contract that a tip is
/// removed only when disproven, never on an inability to prove.
fn escape_hatch_is_honest(argv: &[OsString], token: &str) -> bool {
    let positions = token_positions(argv, token);
    if positions.is_empty() {
        return true;
    }
    positions.iter().any(|&at| {
        let mut probe: Vec<OsString> = argv[..at].to_vec();
        probe.push(OsString::from("--"));
        probe.extend(argv[at..].iter().cloned());
        Cli::try_parse_from(probe).is_ok()
    })
}

/// The subcommand the parser had descended into when it died, by
/// walking argv the way the parser descends.
///
/// Every zelynic top-level flag is boolean except one: `--color-mode
/// <MODE>` (NIGHT-boost-23, the sole value-taker). The walk consumes
/// its two-token space form — the value after `--color-mode` is a
/// bare argv token the parser ate as MODE, so the walk must eat it
/// too or mistake it for the subcommand (the `--color-mode=MODE`
/// one-token form rides the dash-skip below). Past that, the first
/// bare token is either the subcommand the parser descended into or
/// the unrecognized name it died on. The walk stops at the failing
/// token's position — tokens after it never had a parser look at
/// them, so `zelynic --verbos doctor` died at `--verbos` and never
/// reached `doctor` — and at a `--`, because nothing after a double
/// dash can start a subcommand.
///
/// Returns the matched subcommand cloned (name or alias —
/// `find_subcommand` matches both), or `None` for a top-level
/// death: the root usage is the right usage there.
pub(crate) fn failing_subcommand(
    root: &clap::builder::Command,
    argv: &[OsString],
    failing_token: Option<&str>,
) -> Option<clap::builder::Command> {
    let stop_at = failing_token.and_then(|token| token_positions(argv, token).first().copied());
    // The two-token space form of --color-mode leaves its value as
    // the next bare argv token; consume it the way the parser does
    // (a MODE value can be any word, including a real subcommand
    // name — the parser takes it as the value, never the command).
    let mut color_mode_value_pending = false;
    for (i, arg) in argv.iter().enumerate().skip(1) {
        if let Some(stop) = stop_at
            && i >= stop
        {
            break;
        }
        let Some(word) = arg.to_str() else {
            break; // non-UTF-8 cannot name a subcommand
        };
        if color_mode_value_pending {
            color_mode_value_pending = false;
            continue; // the MODE value, not a subcommand candidate
        }
        if word == "--" {
            break; // nothing after -- starts a subcommand
        }
        if word == "--color-mode" {
            color_mode_value_pending = true;
            continue; // its value rides as the next bare token
        }
        if word.starts_with('-') {
            continue; // boolean top-level flag, or --color-mode=MODE
        }
        return root.find_subcommand(word).cloned();
    }
    None
}

/// The full usage line of the command the error belongs to (the
/// regenerated-usage arm of the bridge, NIGHT-boost-13).
///
/// The failing subcommand is found by the walk above; its usage
/// renders under the canonical bin name `zelynic <name>` — the same
/// shape clap itself renders for subcommand deaths — so the
/// regenerated line and the native line agree byte-for-byte. A
/// top-level death gets the root usage.
pub(crate) fn failing_command_usage(
    root: &mut clap::builder::Command,
    argv: &[OsString],
    failing_token: Option<&str>,
) -> clap::builder::StyledStr {
    match failing_subcommand(root, argv, failing_token) {
        Some(sub) => {
            let bin = format!("zelynic {}", sub.get_name());
            sub.bin_name(bin).render_usage()
        }
        None => root.render_usage(),
    }
}

/// Remove the escape-hatch tip the probe disproves.
///
/// Fires only for UnknownArgument errors that still carry the
/// escape-hatch tip (a rescue-injected suggestion already replaced
/// it — the one-tip contract — and clap's other `Suggested` content,
/// the unnecessary-double-dash "remove the '--'" advice, is honest
/// by construction and never touched). The tip is identified by its
/// canonical wording ("... as a value, use '-- ...'") inside the
/// styled suggestion, and the InvalidArg context supplies the token
/// the probe splices.
pub(crate) fn drop_dishonest_escape_hatch(e: &mut clap::Error, argv: &[OsString]) {
    if e.kind() != clap::error::ErrorKind::UnknownArgument {
        return;
    }
    if e.get(ContextKind::SuggestedArg).is_some() {
        return;
    }
    let carries_escape_hatch = match e.get(ContextKind::Suggested) {
        Some(ContextValue::StyledStrs(tips)) => tips
            .iter()
            .any(|tip| tip.to_string().contains("as a value, use")),
        _ => return,
    };
    if !carries_escape_hatch {
        return;
    }
    let Some(ContextValue::String(token)) = e.get(ContextKind::InvalidArg).cloned() else {
        return;
    };
    if escape_hatch_is_honest(argv, &token) {
        return;
    }
    e.remove(ContextKind::Suggested);
}

// ── The pre-parse print-json scan (night-netrunner-5) ──────────────────────
//
// The JSON error contract (`{"error": ..., "tip": ...}` on stdout for
// every usage and parse error) needs the same pre-parse sight the
// color-mode seed above has: a usage error exits through
// `cli::ux::exit_clap_error` BEFORE the parsed `--print-json` field
// exists, and the contract must honor the flag on that lane too —
// a JSON consumer's error surface stays JSON end to end.

/// The pure core over an argv slice so the pins can drive it without
/// touching process state (the forced_color_mode_from_argv shape);
/// the process-global answer is [`print_json_requested`]'s job.
fn print_json_in_argv(argv: &[OsString]) -> bool {
    for arg in argv.iter().skip(1) {
        let Some(word) = arg.to_str() else {
            continue; // non-UTF-8 cannot name the flag
        };
        if word == "--" {
            return false; // nothing after -- is an option
        }
        if word == "--print-json" || word.starts_with("--print-json=") {
            return true;
        }
    }
    false
}

/// Did the raw argv carry the global `--print-json` flag?
///
/// The exact token sets the answer; the `=value` spelling counts too —
/// a malformed value dies as a usage error, and a user who typed the
/// flag asked for JSON on that lane (the value grammar error then
/// rides the contract instead of breaking it). `--` ends the scan
/// because nothing after it is an option; a non-UTF-8 token cannot
/// name the flag. Presence is the answer: the flag is boolean, there
/// is no last-occurrence question.
pub(crate) fn print_json_requested() -> bool {
    let argv: Vec<OsString> = std::env::args_os().collect();
    print_json_in_argv(&argv)
}

// ── The pre-parse color-mode seed (NIGHT-improve-73) ───────────────────────
//
// `--color-mode` must govern EVERY rendered byte of the process, but a
// usage error exits through `cli::ux::exit_clap_error` before `main`
// ever reads the parsed field. This scan mirrors clap's assignment
// closely enough for the error lane: the space form takes the next
// argv token as MODE (even when that token looks like a flag — the
// parser takes it as the value too, and an unusable value dies in the
// bridge with the same verdict either way), the `=` form rides one
// token, the last valid occurrence wins (clap's ArgAction::Set), and
// `--` ends the scan because nothing after it is an option. An
// invalid MODE never seeds here: the parse either fails elsewhere and
// the auto ladder renders the error, or `main`'s authoritative check
// reports the grammar error through the labeled renderer.

/// Resolve the forced capability a raw argv carries, if any.
///
/// Pure over the argv slice so the pins can drive it without touching
/// process state; the process-global seed is [`seed_forced_color_mode`]'s
/// job.
fn forced_color_mode_from_argv(argv: &[OsString]) -> Option<crate::output::ColorCapability> {
    let mut forced = None;
    let mut value_pending = false;
    for arg in argv.iter().skip(1) {
        let Some(word) = arg.to_str() else {
            continue; // non-UTF-8 cannot name the flag or a MODE value
        };
        if value_pending {
            value_pending = false;
            // The space-form value: any word the parser would eat as
            // MODE. Invalid values leave the seed untouched — `main`
            // owns the grammar error.
            if let Ok(cap) = parse_color_mode(word) {
                forced = Some(cap);
            }
            continue;
        }
        if word == "--" {
            break; // nothing after -- is an option
        }
        if let Some(mode) = word.strip_prefix("--color-mode=") {
            if let Ok(cap) = parse_color_mode(mode) {
                forced = Some(cap);
            }
            continue;
        }
        if word == "--color-mode" {
            value_pending = true;
        }
    }
    forced
}

/// Seed the process-global forced capability from raw argv, once,
/// BEFORE the parser runs (NIGHT-improve-73).
///
/// The clap error surface renders through the same capability ladder
/// as every other surface only if the ladder already knows about
/// `--color-mode` when the error fires — and a usage error fires
/// inside `Cli::try_parse()`. The scan lands on the LAST valid
/// occurrence (clap's `ArgAction::Set` contract); the authoritative
/// `main`-side seed after a successful parse is a no-op at the
/// OnceLock when this scan already set the same value the parser
/// read — a divergence would require two `--color-mode` flags with
/// different values on one command line, and both lanes take the
/// last one.
pub(crate) fn seed_forced_color_mode() {
    let argv: Vec<OsString> = std::env::args_os().collect();
    if let Some(cap) = forced_color_mode_from_argv(&argv) {
        set_forced_capability(cap);
    }
}

/// The version REQUEST predicate (night-cafe-1, F7): `-V`/`--version`
/// parse at every level (the root's global flag, root.rs's own doc),
/// but a verb with required positionals (strict, block, eagle-eyes)
/// dies `MissingRequiredArgument` BEFORE main can read the parsed
/// field — `zelynic s -V` rendered a usage error naming a
/// `--version` flag the verb never declares, the documented
/// every-level contract broken exactly where a verb takes a required
/// positional. The help door's twin: the error is the
/// missing-positional kind AND the raw argv carries the version
/// token VERBATIM before any `--` (an escaped `-V` is a VALUE — the
/// escape hatch turns every later token into one, the same
/// no-proof-no-verdict law `subcommand_local_help` runs; a clustered
/// short (`-vV`) is not a verbatim spelling and keeps the error).
pub(crate) fn version_requested_in_argv(e: &clap::Error, argv: &[OsString]) -> bool {
    if e.kind() != clap::error::ErrorKind::MissingRequiredArgument {
        return false;
    }
    for arg in argv.iter().skip(1) {
        if arg.as_os_str() == std::ffi::OsStr::new("--") {
            return false; // nothing after -- is an option
        }
        match arg.to_str() {
            Some("-V") | Some("--version") => return true,
            _ => {}
        }
    }
    false
}

// The argv-forensics pins live under the single test/ tree
// (cosmostrix Pattern C), #[path]-wired exactly like the ux tests.
#[cfg(test)]
#[path = "../../test/cli/argv_tests.rs"]
mod argv_tests;
