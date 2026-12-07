// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The help verb's topic door (night-focus-2, P6-a) — its own module
//! since the 600-line law split it from the reference renderer
//! (NIGHT-improve-44, a pure move: the shapes below are byte-for-byte
//! the shapes help.rs carried).
//!
//! `zelynic help` was a dead end for the muscle memory every clap
//! tool trains: the single-tier surface (NIGHT-improve-3) disabled
//! clap's auto help subcommand, and the redirect tip answered with
//! "run 'zelynic --help'" — a deliberate detour the owner has now
//! retired (the P6 approval): cargo, docker and gh all ship `help`
//! and `help <verb>`. The verb rides the house's own surfaces: bare,
//! the exact bytes `--help` prints; with a topic, the exact bytes
//! that verb's `--help` prints (the same local-help render the error
//! bridge's `-h` door runs, styles and 16-rung mapping included);
//! unknown topic, the usage-class exit-2 block with the vocabulary
//! named — and, since S-H5 closed, the nearest-repair line the direct
//! typo door speaks.

/// The pure topic resolver (pinned in test/cli/help_topic_tests.rs):
/// the visible subcommand the topic names, by canonical name or
/// short alias. Hidden vocabulary resolves to None — what the help
/// hides, help cannot name (the hunt-Z9 law, the same filter the
/// error bridge's suggestion engine runs).
#[must_use]
pub(crate) fn resolve_topic(topic: &str) -> Option<clap::builder::Command> {
    use clap::CommandFactory;
    crate::cli::Cli::command()
        .find_subcommand(topic)
        .filter(|sub| !sub.is_hide_set())
        .cloned()
}

/// The nearest-repair sentence for an unknown help topic (S-H5) —
/// the same engine, thresholds and candidates the direct typo door
/// speaks, so `zelynic help blockk` names 'block' exactly as
/// `zelynic blockk` does. The topic parses against a fresh command
/// tree: clap's InvalidSubcommand carries its SuggestedSubcommand
/// candidates, the hidden ones drop (the hunt-Z9 law — what the help
/// hides, help cannot name), and the sentence rides the shared law
/// the JSON contract renders. Flag-shaped topics and parse shapes
/// that are not an unrecognized subcommand answer nothing — the flat
/// verb list stays the honest shape, and the door never fabricates
/// advice.
fn nearest_topic_suggestion(topic: &str) -> Option<String> {
    use clap::CommandFactory;
    use clap::error::{ContextKind, ContextValue, ErrorKind};

    if topic.starts_with('-') {
        return None;
    }
    let err = crate::cli::Cli::command()
        .try_get_matches_from_mut(["zelynic", topic])
        .err()?;
    if err.kind() != ErrorKind::InvalidSubcommand {
        return None;
    }
    let candidates: Vec<String> = match err.get(ContextKind::SuggestedSubcommand) {
        Some(ContextValue::String(s)) => vec![s.clone()],
        Some(ContextValue::Strings(list)) => list.clone(),
        _ => return None,
    };
    let visible: Vec<String> = candidates
        .into_iter()
        .filter(|name| {
            crate::cli::Cli::command()
                .find_subcommand(name.as_str())
                .is_none_or(|sub| !sub.is_hide_set())
        })
        .collect();
    crate::cli::json_error::subcommand_suggestion_sentence(&visible)
}

/// Handle `zelynic help [TOPIC]` — the reference bare, one verb's
/// help door with a topic, the usage-class block for an unknown one.
pub(crate) fn handle_topic(topic: Option<&str>) -> anyhow::Result<()> {
    use crate::output::{ColorCapability, capability, eprintln_error_labeled};

    let Some(topic) = topic else {
        // Bare: the whole reference — the same surface `--help` and
        // the bare invocation print. The --print-json honesty note
        // already rode at the dispatch gate (help is not a JSON
        // surface), one note, this render stays byte-clean.
        crate::commands::help::print_help();
        return Ok(());
    };
    match resolve_topic(topic) {
        Some(sub) => {
            // The exact bytes `<verb> --help` prints: the local-help
            // door's own render — the canonical bin name, the brand
            // styles, the 16-rung palette mapping — on stdout, exit
            // 0. The door canonicalizes the typed alias to the
            // canonical name (`help s` renders "Usage: zelynic
            // strict"), the house law `zelynic s -h` already keeps.
            let bin = format!("zelynic {}", sub.get_name());
            let styles = if capability() == ColorCapability::Color16 {
                crate::cli::clap_styles_16()
            } else {
                crate::cli::clap_styles()
            };
            let help = sub.bin_name(bin).styles(styles).render_long_help();
            match capability() {
                ColorCapability::Mono => println_safe!("{help}"),
                _ => println_safe!("{}", help.ansi()),
            }
            Ok(())
        }
        None => {
            // Unknown topic: a usage-class error — the color-mode
            // grammar's exit-2 shape (the JSON door, the labeled
            // render, exactly one footer). S-H5 closes here: a
            // near-miss topic carries the same nearest-repair line
            // the direct typo door speaks (the shared engine and
            // sentence), above the verb list it already taught.
            let reason = format!("unknown help topic '{topic}'");
            let repair = nearest_topic_suggestion(topic);
            if crate::cli::argv::print_json_requested() {
                let mut tip = repair.map(|s| format!("{s}; ")).unwrap_or_default();
                tip.push_str(
                    "the verbs: strict, block, unstrict, recover, status, list-apps, \
                     eagle-eyes, doctor, sig",
                );
                crate::cli::json_error::exit_json(&reason, &tip);
            }
            let repair_line = match &repair {
                Some(sentence) => format!("  tip: {sentence}\n"),
                None => String::new(),
            };
            eprintln_error_labeled(&format!(
                "{reason}\n{repair_line}  \
                 tip: the verbs: strict, block, unstrict, recover, status, \
                 list-apps, eagle-eyes, doctor, sig\n  \
                 tip: the whole reference: zelynic help (or 'zelynic --help')"
            ));
            eprintln_safe!("\n{}", crate::cli::ux::help_footer());
            std::process::exit(2);
        }
    }
}

// night-focus-2: the help-verb pins — the topic resolver's contract
// (visible verbs, the short aliases, the hidden vocabulary and junk
// resolve to nothing), the single-test-tree wiring (cosmostrix
// Pattern C).
#[cfg(test)]
#[path = "../../test/cli/help_topic_tests.rs"]
mod help_topic_tests;
