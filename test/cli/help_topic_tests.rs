// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-focus-2 (P6-a): the help verb's topic-resolver pins.
//!
//! `zelynic help [TOPIC]` answers the clap-tool muscle memory the
//! single-tier surface retired to a redirect tip (the owner's P6
//! approval): bare, the whole reference; with a topic, that verb's
//! own help door. The resolver is the contract's core — visible
//! verbs resolve, short aliases resolve to their canonical verb,
//! the hidden vocabulary and junk resolve to nothing (what the help
//! hides, help cannot name — the hunt-Z9 law the error bridge's
//! suggestion filter runs on the other door).

use super::{nearest_topic_suggestion, resolve_topic};

/// Every visible verb resolves by its canonical name — `help` itself
/// included (the door can describe the door).
#[test]
fn resolve_topic_names_every_visible_verb() {
    for name in [
        "strict",
        "block",
        "unstrict",
        "recover",
        "status",
        "list-apps",
        "eagle-eyes",
        "doctor",
        "sig",
        "help",
    ] {
        assert!(
            resolve_topic(name).is_some(),
            "{name} is a visible verb and must resolve"
        );
    }
}

/// The short aliases ride: the resolver hands back the CANONICAL
/// verb, so `help s` renders the strict door (the same canonical
/// bin name the error bridge's local-help door keeps).
#[test]
fn resolve_topic_rides_the_short_aliases() {
    for (alias, canonical) in [
        ("s", "strict"),
        ("b", "block"),
        ("u", "unstrict"),
        ("ee", "eagle-eyes"),
    ] {
        let sub = resolve_topic(alias).expect("the alias must resolve");
        assert_eq!(
            sub.get_name(),
            canonical,
            "{alias} resolves to the canonical {canonical}"
        );
    }
}

/// The hidden vocabulary and junk resolve to nothing: the probe pair
/// stays unnameable (the hunt-Z9 law), a typo is the usage-class
/// block, and an empty topic is no topic.
#[test]
fn resolve_topic_refuses_hidden_vocabulary_and_junk() {
    for name in [
        "__probe-server",
        "__probe-client",
        "strictt",
        "helpp",
        "statuss",
        "",
    ] {
        assert!(
            resolve_topic(name).is_none(),
            "'{name}' must resolve to nothing"
        );
    }
}

// ── S-H5 closes: the topic door speaks the direct door's repair ────
//
// The gap the rev-4 manual recorded (`zelynic help blockk` answered
// the flat verb list where `zelynic blockk` named 'block') closes by
// giving the topic door the SAME engine: the typo parses against a
// fresh command tree, clap's candidates ride, the hidden ones drop,
// and the sentence is the shared law the JSON contract renders.

/// A near-miss topic carries the same candidate sentence the direct
/// door prints on the same binary — the family join, alias included
/// ('b' scores too). The implementation guarantees the shared engine
/// (both doors parse the same typo against the same command tree),
/// so the two doors can never disagree; this pin freezes the live
/// bytes the way the JSON contract's strictt pin does — a clap
/// dependency bump that shifts the scorer fails loudly here.
#[test]
fn unknown_topic_speaks_the_direct_doors_nearest_repair() {
    assert_eq!(
        nearest_topic_suggestion("blockk").as_deref(),
        Some("some similar subcommands exist: 'b', 'block'"),
        "the topic door speaks the direct door's exact sentence"
    );
}

/// A strict-family typo joins the plural family — the same candidate
/// list the direct door's capture shape carries.
#[test]
fn unknown_topic_joins_the_plural_family() {
    assert_eq!(
        nearest_topic_suggestion("strictt").as_deref(),
        Some("some similar subcommands exist: 's', 'unstrict', 'strict'"),
        "the family join is one verdict, the candidates quoted after it"
    );
}

/// No candidate, no fabricated advice: junk keeps the flat shape.
#[test]
fn junk_topic_answers_no_suggestion() {
    assert_eq!(nearest_topic_suggestion("xq"), None);
    assert_eq!(nearest_topic_suggestion(""), None);
}

/// The hunt-Z9 law rides the topic door too: the hidden vocabulary
/// never surfaces as a repair — the exact spelling resolves clean
/// (the parse answers Ok, no error to carry candidates), and a typo
/// of a hidden name has its candidates dropped.
#[test]
fn hidden_vocabulary_never_surfaces_as_a_topic_suggestion() {
    assert_eq!(nearest_topic_suggestion("__probe-serve"), None);
    assert_eq!(nearest_topic_suggestion("__probe-serv"), None);
}

/// Flag-shaped topics answer nothing: the escape hatch and the
/// help-door flags are not verb spellings, the flat list stays.
#[test]
fn flag_shaped_topics_answer_no_suggestion() {
    assert_eq!(nearest_topic_suggestion("--verbos"), None);
    assert_eq!(nearest_topic_suggestion("--help"), None);
}
