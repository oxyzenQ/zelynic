// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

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

use super::resolve_topic;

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
