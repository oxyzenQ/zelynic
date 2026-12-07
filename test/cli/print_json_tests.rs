// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Unit pins for the `--print-json` scope contract (NIGHT-boost-24,
//! the W3 wording night-focus-4), kept in the repo's single test/
//! tree (cosmostrix Pattern C) and #[path]-wired from cli/mod.rs. The
//! contract has two halves that must agree: the NOTE a user reads on
//! stderr when the flag rides a text surface, and the CLASSIFICATION
//! the dispatcher consults. A surface named in the note must honor
//! the flag, and a surface that honors the flag must never trigger
//! the note — this file pins both directions so the two tables
//! cannot drift apart.

use super::scope::print_json_scope_note;
use super::{Commands, command_honors_print_json};

/// The note's exact shape: the flag name, the scope verdict, the
/// parenthesized report list. A script owner reads this line once
/// and trusts it, so the wording is pinned as literal text. The
/// verdict never claims "ignored" again (W3): the error door IS
/// armed on the same invocation that carries this note.
#[test]
fn scope_note_names_the_contract() {
    let note = print_json_scope_note();
    assert!(
        note.starts_with("--print-json arms the error door only (JSON reports: "),
        "the note must lead with the flag and the scope verdict, got: {note}"
    );
    assert!(
        !note.contains("ignored"),
        "the error door contradicts the ignored verdict, got: {note}"
    );
    assert!(
        note.ends_with(')'),
        "the report list closes the note, got: {note}"
    );
    // The honoring set is per-build; this suite runs both shapes, so
    // the pin is the shape, and doctor — the always-compiled report —
    // must be present in every build's list.
    assert!(
        note.contains("doctor"),
        "doctor honors the flag in every build, got: {note}"
    );
}

/// Every surface the note names must classify as honoring — and the
/// converse must hold for a representative text surface of each class:
/// the no-subcommand help fallback, an enforcement verb, and the live
/// monitor. If a new report command joins the surface set, adding it
/// to JSON_SURFACE_COMMANDS without the classification (or vice
/// versa) fails here.
#[test]
fn note_and_classification_agree_both_ways() {
    let note = print_json_scope_note();
    let listed = note
        .trim_start_matches("--print-json arms the error door only (JSON reports: ")
        .trim_end_matches(')');
    assert!(!listed.is_empty(), "the surface list cannot be empty");

    for surface in listed.split(", ") {
        let honors = match surface {
            "status" => command_honors_print_json(Some(&Commands::Status)),
            "list-apps" => command_honors_print_json(Some(&Commands::ListApps)),
            // NIGHT-master-1: the one-shot depth report is a JSON
            // surface; the live TUI monitor is not (one command,
            // two modes, split on the depth flag).
            "eagle-eyes --depth" => command_honors_print_json(Some(&Commands::EagleEyes {
                targets: Some("12345".to_string()),
                interval: None,
                focus: None,
                depth: true,
                deep: false,
            })),
            "doctor" => command_honors_print_json(Some(&Commands::Doctor)),
            other => panic!("unknown surface named in the note: {other}"),
        };
        assert!(
            honors,
            "the note names '{surface}', so it must honor the flag"
        );
    }

    // The text surfaces: help fallback, enforcement, monitor.
    assert!(
        !command_honors_print_json(None),
        "the no-subcommand help fallback renders text"
    );
    assert!(
        !command_honors_print_json(Some(&Commands::Recover)),
        "recover renders text"
    );
    assert!(
        !command_honors_print_json(Some(&Commands::EagleEyes {
            targets: None,
            interval: None,
            focus: None,
            depth: false,
            deep: false
        })),
        "the live monitor renders a TUI, not a JSON document"
    );
}

/// NIGHT-master-1: the eagle-eyes command splits on its mode — the
/// one-shot --depth report honors --print-json, the live TUI monitor
/// does not. One command, two surfaces, one honest classification.
#[cfg(feature = "ebpf")]
#[test]
fn depth_report_honors_the_flag_live_monitor_does_not() {
    assert!(command_honors_print_json(Some(&Commands::EagleEyes {
        targets: Some("12345".to_string()),
        interval: None,
        focus: None,
        depth: true,
        deep: false
    })));
    assert!(!command_honors_print_json(Some(&Commands::EagleEyes {
        targets: Some("12345".to_string()),
        interval: None,
        focus: None,
        depth: false,
        deep: false
    })));
}

/// The enforcement verbs parse `--print-json` (it is global) and then
/// ignore it — the classification must say false for a strict-family
/// representative, the exact surface class the owner audited.
#[test]
fn enforcement_verbs_do_not_honor_the_flag() {
    let strict = Commands::Strict {
        target: Some("brave".to_string()),
        rate: None,
        download: None,
        upload: None,
        all: false,
        force_this: false,
        no_test: false,
        per_socket: false,
        floor: None,
        ceil: None,
        // improve-40-b: the per-direction bracket spellings ride the
        // same construction surface.
        floor_download: None,
        floor_upload: None,
        ceil_download: None,
        ceil_upload: None,
        during: None,
    };
    assert!(
        !command_honors_print_json(Some(&strict)),
        "strict renders its branded text report"
    );
}
