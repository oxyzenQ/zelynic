// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The single help authority for `zelynic --help` (NIGHT-improve-3:
//! the former `--help-all` reference and the top-level help merged
//! into one flag, cosmostrix v30-simplify lineage; NIGHT-hunt-12: the
//! `man` subcommand and its troff renderer are gone — `--help` is the
//! only reference surface).
//!
//! The integration tests pin this module: every subcommand the CLI
//! exposes must appear in the output, and it must carry the verb
//! group headings (NIGHT-improve-5: strict / block / unstrict, plus
//! monitor and system — NIGHT-blade-2 dissolved the one-command
//! "limit" group when limit-all joined the strict family), so adding
//! a command or reshuffling a group without updating this module
//! fails the suite.
//!
//! Example layout (NIGHT-boost-4, owner mandate): every runnable
//! example is an annotated PAIR — the `#` note on its own line ABOVE
//! the command, the command itself in status green. The old inline
//! right-side comments drifted out of alignment across examples and
//! read as visual noise. The [`example`] helper below is the one
//! place that renders the pair, so the layout cannot drift per
//! section.
//!
//! NIGHT-hunt-35 (the masterclass tidy, owner mandate — symmetric,
//! compact, simple): the synopsis lines are their own tier — every
//! command usage line renders through the [`synopsis`] helper in
//! calm grey, one tier below the purple headings and one above the
//! default prose (white usage lines strained the eyes; grey says
//! "grammar, not content", the same tier law the eagle-eyes footer
//! rides). Each synopsis carries the WHOLE grammar on one line —
//! both lanes of the target (`<target> or <target::target::target>`)
//! plus the ONE pointer token `[options — see Pro mode]` instead of an
//! in-synopsis flag enumeration; Pro mode owns every flag's
//! spelling, and the help_pins ADVANCED_FLAGS fence holds that
//! completeness. Flag tables render ONE description column per
//! section (continuations aligned to it), and since NIGHT-hunt-39
//! the whole flag estate — Global options, Rate formats, Pro mode,
//! the flag_row tier-and-column law — lives in help_flags.rs (the
//! 600-line no-mercy cap's split: every spelling surface, one
//! module): every flag spelling renders in the same calm grey the
//! synopses ride, span-exact, with the examples staying solid
//! green and NO_COLOR=1 staying default. The hunt-39 peak
//! extension (owner approved, one-line tier decisions — the law
//! was already set in flag_row) carries the tier to the OTHER
//! grammar spellings: every target-form token — the placeholder
//! shapes (<process_name>, <cgroup_id>, <a>::<b>::<c>), the
//! cg:<cgroup_id> display prefix, and the container URI forms
//! (docker://<name>, k8s://<namespace>/<pod>, netns://<name>, iface://<name>) — rides the same
//! grey tier through the [`target_row`] helper, the target
//! grammar's computed-column twin of flag_row. Grammar is grey;
//! concrete examples (brave, 73386, cg:73386) and prose stay
//! default.

use crate::output::{brand_bold, grey, ok};

/// Print the end-to-end reference: usage, commands, flags, formats,
/// safety guards, and examples.
///
/// Brand identity (cosmostrix help format): the banner and every
/// section heading render in brand purple #A855F7 (bold); body text
/// stays in the terminal default color so the reference remains
/// readable and diff-friendly when piped. Four deliberate
/// exceptions shape the visual hierarchy: every command synopsis
/// renders in calm grey #8B8B8B (NIGHT-hunt-35 — the white usage
/// lines strained the owner's eyes; grammar is context, not
/// content), every flag spelling renders in the same calm grey
/// (NIGHT-hunt-39 — the owner's mandate: flags are grammar wherever
/// they appear, table columns and inline mentions alike), every
/// target-form token rides it too (the hunt-39 peak extension,
/// owner approved — placeholder shapes, the cg: prefix form, the
/// container URIs: target grammar is grammar, the target_row law),
/// and every runnable example line renders in status green #50FA7B
/// (NIGHT-boost-4 — the affirmative "this is what you type" tier).
/// Purple headings, grey grammar — synopses whole-line, flag
/// spellings token-wise — default prose, green examples: four tiers,
/// one law each.
pub(crate) fn print_help() {
    println_safe!(
        "{}",
        brand_bold("━━━ zelynic — per-app network rate limiter ━━━")
    );
    println_safe!();
    println_safe!("Rate-limit and monitor any app's network speed. Pure eBPF, no daemon.");
    println_safe!();
    println_safe!("{}", brand_bold("Usage:"));
    println_safe!("  {}", grey("zelynic <command> [target] [rate] [options]"));
    println_safe!();
    println_safe!("{}", brand_bold("Examples:"));
    println_safe!("  {}", ok("sudo zelynic strict brave 100kb"));
    println_safe!("  {}", ok("zelynic doctor"));
    println_safe!("  {}", ok("zelynic -V"));
    println_safe!();
    println_safe!("{}", brand_bold("Commands:"));
    println_safe!();
    // NIGHT-improve-5: commands grouped by verb (strict / block /
    // unstrict, plus monitor and system) so the 14-command surface
    // (NIGHT-boost-1: observe + top merged into eagle-eyes)
    // scans as chunks instead of one flat wall. Group
    // headings carry the same brand purple as section headings; each
    // synopsis sits on its own line with the description and
    // examples indented below — no more 120-char mixed lines.
    // NIGHT-blade-2: strict-all rode the strict group (the former
    // one-command "limit" group dissolved with the rename).
    // NIGHT-improve-53 (the masterclass unification): each family is
    // ONE verb now — strict, block, unstrict — with the '::' list
    // grammar riding the same spelling. The single/multi/-single/
    // -multi spellings are retired (the redirect table owns them).
    // NIGHT-improve-54: the -all sweeps retired too — --all is a
    // lane of each family verb, documented in the Pro mode section.
    println_safe!("  {}", brand_bold("strict — apply rate limits"));
    println_safe!();
    // NIGHT-hunt-35 (the synopsis law): one line, the whole grammar —
    // both lanes of the target, the rate slots, and the ONE pointer
    // token. The flag spellings live in Pro mode (their complete,
    // pinned home); the old --per-socket-only enumeration was neither
    // complete nor simple.
    synopsis(
        "zelynic strict <target> or <target::target::target> [rate] [-d <rate>] [-u <rate>] [options — see Pro mode]",
    );
    println_safe!("    Limit one app's network speed, or a '::'-separated list sharing");
    println_safe!("    ONE rate (group limit: if one member downloads at full rate,");
    println_safe!("    the others get nothing). 's' is the short alias.");
    // NIGHT-hunt-35 (compact): every example teaches exactly one
    // thing — the -u-alone pair died (the both-rates example already
    // types -u), and the short-alias pair died below (four other
    // examples already type 's').
    example("both dl+ul = 100kb", "sudo zelynic strict brave 100kb");
    example("download only", "sudo zelynic strict brave -d 100kb");
    example(
        "both, different rates",
        "sudo zelynic strict firefox -d 1mb -u 500kb",
    );
    example(
        "per-connection cap (server)",
        "sudo zelynic s nginx 500kb --per-socket",
    );
    example(
        "a group sharing one rate",
        "sudo zelynic s brave::curl::pacman 1mb",
    );
    example(
        "cgroup ids, list form",
        "sudo zelynic s cg:1234::1245 100kb",
    );
    example("docker container", "sudo zelynic s docker://nginx 100kb");
    example("kubernetes pod", "sudo zelynic s k8s://prod/web-abc 1mb");
    example("named netns", "sudo zelynic s netns://sandbox 500kb");
    example("vrf domain", "sudo zelynic s iface://red 2mb");
    println_safe!();
    // NIGHT-hunt-35: the container note nests INSIDE the strict
    // block (indent 4, the description column) — it is strict-family
    // content, not a stray block at the section margin.
    println_safe!("    Container targets resolve to the workload's cgroup:");
    // The hunt-39 peak extension: the container URI forms are
    // target-form tokens — grammar — so their spellings ride the
    // grey tier inline (the same span-exact law the flag mentions
    // carry; the prose around them stays default).
    println_safe!(
        "    {} (or id prefix) via the Engine API,",
        grey("docker://<name>")
    );
    println_safe!(
        "    {} via the kubelet's pod log dirs.",
        grey("k8s://<namespace>/<pod>")
    );
    println_safe!(
        "    {} through its member processes.",
        grey("netns://<name>")
    );
    println_safe!(
        "    {} (a VRF domain, via ip vrf exec).",
        grey("iface://<name>")
    );
    println_safe!("    unstrict accepts the same references.");
    println_safe!();
    println_safe!("  {}", brand_bold("block — cut internet access"));
    println_safe!();
    synopsis("zelynic block <target> or <target::target::target> [options — see Pro mode]");
    println_safe!("    Block one app from the internet entirely, or a");
    println_safe!("    '::'-separated list. 'b' is the short alias.");
    example("cut one app off", "sudo zelynic block brave");
    example("cut a whole group", "sudo zelynic b brave::curl::pacman");
    println_safe!();
    println_safe!("  {}", brand_bold("unstrict — remove limits & recover"));
    println_safe!();
    synopsis("zelynic unstrict <target> or <target::target::target> [options — see Pro mode]");
    println_safe!("    Remove the rate limit from one app or a '::'-separated list.");
    println_safe!("    'u' is the short alias.");
    example("remove one app's limit", "sudo zelynic unstrict brave");
    example("bulk removal", "sudo zelynic u brave::curl::pacman");
    println_safe!();
    synopsis("zelynic recover");
    println_safe!("    Clean orphaned BPF pins after a crash (SIGKILL, OOM, power loss).");
    println_safe!("    Safe to run anytime — does nothing if state is clean.");
    println_safe!();
    println_safe!("  {}", brand_bold("monitor — traffic visibility"));
    println_safe!();
    synopsis("zelynic status");
    println_safe!("    Show active limits and watchdog status.");
    // night-dragon-fly-3 (the battery's own refusal): unprivileged
    // status answers "root required" while list-apps degrades with an
    // honest census warning — the reference names which of the two
    // lanes needs the privilege, so the refusal is never a surprise.
    println_safe!("    Needs root for the live counters — list-apps degrades without it.");
    // NIGHT-dinner-11: the owner read "allowed 3.4gb / dropped 4.4 mb"
    // as a mystery — the pair's semantics belong ON the surface he
    // was looking at, not only in docs/USAGE.md. night-ux-6: the
    // wording IS the live footer's own sentences (the night-docs-1
    // counters footer, display_lines::counters_footer_lines) —
    // cumulative since apply, the saver-lanes reading of a small
    // dropped, the ingress/egress direction law, and the unstrict
    // reset — so the reference can never contradict the surface it
    // describes (the old "allowed passed the budget, dropped
    // exceeded it" phrasing was the pre-night-docs-1 footer).
    println_safe!("    allowed / dropped: cumulative since apply. Small dropped = the saver");
    println_safe!("    lanes working; ingress drops burn quota, egress drops save it.");
    println_safe!("    (unstrict clears both)");
    println_safe!();
    synopsis("zelynic list-apps");
    println_safe!("    List apps with their cgroup IDs.");
    println_safe!();
    synopsis("zelynic eagle-eyes [targets] [options — see Pro mode]");
    // NIGHT-hunt-35 (compact): the same contracts, four lines
    // lighter — every pinned needle (the q-only quit key, --depth's
    // single spelling, the one-shot report inventory) rides tighter
    // prose, and the retired-vocabulary parentheticals stay gone.
    println_safe!("    The unified live monitor ('ee' is the short");
    println_safe!("    alias). Apps ranked by session accumulation — rank 1 eats the");
    println_safe!("    internet right now; rows follow the terminal height, high to");
    println_safe!("    low. Exit with q (the only quit key).");
    println_safe!("    Targets are autodetected: digits = cgroup ID (see list-apps), the");
    println_safe!("    display prefix cg:73386 round-trips, a name = process — one");
    println_safe!("    target opens the deep focus view (per-direction deltas, rate,");
    println_safe!("    lifetime, socket endpoints).");
    // NIGHT-hunt-39: the inline flag mentions ride the grey tier
    // too — the law is the spelling, wherever it appears on the
    // surface.
    println_safe!(
        "    One-shot deep inspection: {} prints the full report —",
        grey("--depth")
    );
    println_safe!("    package id/name, user, cgroup path, enforcement, per-process");
    println_safe!("    census, the traffic focus section — then exits. Pipe-friendly:");
    println_safe!(
        "    {} is the only spelling; {} emits the",
        grey("--depth"),
        grey("--print-json")
    );
    println_safe!(
        "    machine-readable document; {} tunes the traffic",
        grey("--focus <1s-30s>")
    );
    println_safe!("    window (default 3s).");
    example("all apps, ranked", "sudo zelynic eagle-eyes");
    example("one app, deep view", "sudo zelynic eagle-eyes brave");
    example(
        "watch specific targets",
        "sudo zelynic eagle-eyes 12345/brave/firefox",
    );
    example("calmer cadence", "sudo zelynic eagle-eyes --interval 3s");
    example("deep report, one shot", "sudo zelynic ee cg:1234 --depth");
    example(
        "deep report, 5s traffic window",
        "sudo zelynic ee cg:1234 --depth --focus 5s",
    );
    example(
        "the report as JSON",
        "sudo zelynic ee 12345 --depth --print-json",
    );
    println_safe!();
    println_safe!("  {}", brand_bold("system — support"));
    println_safe!();
    synopsis("zelynic doctor");
    println_safe!(
        "    Check host eBPF support and this binary's build facts — the libc flavor verdict leads, the BUILD block (version, commit, variant, rustc, profile) follows."
    );
    println_safe!();
    // night-signature-advanced-1: the provenance surface joins the
    // support group — the report a maintainer runs to prove the
    // binary they hold was built by the owner's pipeline.
    synopsis("zelynic sig");
    println_safe!(
        "    Render the six-depth provenance signature (runtime-identity, embedded-marker, anchor-integrity, binary-self-hash, object-integrity, commit-signature) — exits 1 on any failed depth."
    );
    println_safe!();
    // night-focus-2 (P6-a): the help verb joins the support group —
    // the cargo/docker/gh convention door: the whole reference bare,
    // one verb's help door with a topic, the exact bytes that verb's
    // own --help prints.
    synopsis("zelynic help [topic]");
    println_safe!(
        "    The reference again, or one verb's help door — 'help strict' prints exactly what 'zelynic strict --help' prints (short aliases ride: 'help s'). Bare, the whole reference."
    );
    println_safe!();
    // NIGHT-improve-25: the two-letter aliases — every enforcement
    // verb plus the monitor in two keystrokes. Documented as a
    // compact table after the command groups, so the canonical
    // names stay the vocabulary of the reference and the short forms
    // read as the typing shortcut they are.
    // NIGHT-boost-29 (tidy data): one alias per line in the explicit
    // `alias = canonical` form. The old three-column packing leaned
    // on column alignment alone — no separator between the pair, so
    // the eye had to count gaps to tell which short form belonged to
    // which verb (the owner's "asymmetric tidy data" audit). The
    // equals sign is the one-glance contract every row now carries,
    // and a wide label column needs no alignment guesswork. The same
    // `=` pairing is the format README and docs/USAGE.md already
    // teach, so the reference and the docs read identically.
    // NIGHT-improve-53: the single/multi pairs collapsed into one
    // verb per family. NIGHT-improve-54: the -all sweeps retired
    // into the --all lanes — four aliases now (the sweeps' sa/ba/ua
    // died with their verbs, the redirect table owns them).
    println_safe!("{}", brand_bold("Short aliases:"));
    println_safe!("  s = strict");
    println_safe!("  b = block");
    println_safe!("  u = unstrict");
    println_safe!("  ee = eagle-eyes");
    println_safe!();
    // NIGHT-hunt-39: the flag estate (Global options, Rate formats,
    // Pro mode) lives in help_flags.rs -- the 600-line no-mercy
    // cap's split: one concern, one module -- every spelling
    // surface together, the flag_row law included.
    crate::commands::help_flags::print_flag_tables();
    println_safe!();
    println_safe!("{}", brand_bold("Target formats:"));
    // The hunt-39 peak extension (owner approved): every row rides
    // target_row — the token in the grey grammar tier, the
    // description in default prose, one computed description column
    // (18) so the geometry cannot drift per row. Concrete examples
    // (brave, 73386) are content and stay default; the placeholder
    // shapes and the cg: prefix form are grammar and go grey.
    target_row("  ", "<process_name>", "e.g., brave, firefox, curl");
    target_row(
        "  ",
        "<cgroup_id>",
        "e.g., 73386 (use 'zelynic list-apps' to find)",
    );
    // NIGHT-dinner-10: the display prefix is a real third form, not a
    // decoration — every output surface prints cgroups as `cg:73386`
    // (the status table, the eagle-eyes footer, the unstrict echo),
    // and the eagle-eyes footer's suggested command carries it
    // verbatim. The grammar section must list what the tool itself
    // tells users to paste (NIGHT-boost-37's round-trip contract).
    target_row(
        "  ",
        "cg:<cgroup_id>",
        "the display prefix every surface prints (cg:73386) —",
    );
    println_safe!("                  paste it back: the same direct target as the bare ID");
    // NIGHT-improve-53: the masterclass list law — '::' separates
    // the members of a list (strict / block / unstrict all route on
    // it); the single ':' belongs to the target's own grammar (the
    // cg: display prefix, the container URIs), which is why the
    // list separator doubles it. NIGHT-hunt-35: the token re-spells
    // to the concrete three-member shape (the synopsis' own
    // <target::target::target>) so it sits in the section's one
    // description column.
    target_row(
        "  ",
        "<a>::<b>::<c>",
        "list members for the group lane — the '::' separator",
    );
    println_safe!("                  cannot collide with the single ':' the cg: prefix and");
    println_safe!("                  the container URIs own");
    // night-dragon-fly-3 (the battery's doc gap): eagle-eyes' target
    // list rides its OWN separator — '/' — and the root reference
    // never named it (the `eagle-eyes 12345/brave/firefox` example
    // above was the only spelling of the grammar, undocumented). One
    // row teaches it beside the '::' row it is easily confused with.
    target_row(
        "  ",
        "<a>/<b>/<c>",
        "list members for eagle-eyes — the '/' separator rides the",
    );
    println_safe!("                  monitor lane: mixed ids and names (12345/brave/firefox)");
    // night-cafe-1 (F17, the R06 find): the separator collides with
    // the one real name class that carries '/' — kernel threads
    // (napi/phy0-0) — and the ':' collision's excuse above was the
    // only collision note on the surface. The escape is the same
    // round-trip the cg: row teaches: watch the thread by its id.
    println_safe!("                  a name carrying '/' (kernel threads: napi/phy0-0)");
    println_safe!(
        "                  cannot ride the list — watch it by its cg:<id> from list-apps"
    );
    // NIGHT-dinner-11: the no-match contract rides the grammar
    // section — the forms above are what a target must resolve to,
    // and one that resolves to nothing is rejected, not soft-exited
    // (the eBPF-verifier lineage the owner specced for the CLI).
    println_safe!("  A target that matches nothing is a hard error (exit 1) — never a");
    println_safe!(
        "  silent no-op; the {} reset on an already-clean system exits 0.",
        grey("--all")
    );
    println_safe!();
    println_safe!("{}", brand_bold("Safety:"));
    println_safe!("  • Min-rate guard: rejects < 1kb");
    println_safe!(
        "  • Dangerous target warning: {} system processes blocked by default",
        crate::commands::safety::DANGEROUS_TARGETS.len()
    );
    println_safe!("  • Fail-safe: BPF returns allow on any error path");
    println_safe!("  • One option lifts every guard: {}", grey("--force-this"));
    println_safe!();
    println_safe!("{}", brand_bold("Scripting and rescue:"));
    // NIGHT-hunt-15: the command blocks above each carry their own
    // examples (NIGHT-improve-5) — this section holds ONLY the three
    // workflows whose blocks have no example lines, so every example
    // appears exactly once on the surface. Same annotated-pair format
    // as the group blocks (NIGHT-boost-4), at the section's own
    // two-space indent. NIGHT-hunt-35: the 'u --all' pair died here —
    // improve-54 had already given the sweep its Pro mode example,
    // and one command teaches exactly once (the no-duplicate law
    // restored after the merge drifted past it). night-dragon-fly-3:
    // the section carries its own title now — the reference ends on
    // its strongest section with the role named, not a second
    // "Examples:" heading the top block already owns.
    println_safe!("  # Check what's limited (JSON for scripts)");
    println_safe!(
        "  {}",
        ok("sudo zelynic status --print-json | jq '.limits[]'")
    );
    println_safe!();
    println_safe!("  # Recover from a crash (clean orphaned pins)");
    println_safe!("  {}", ok("sudo zelynic recover"));
    println_safe!();
    println_safe!("  # Rescue a terminal broken by a kill -9 TUI death");
    println_safe!("  {}", ok("zelynic --reset-terminal"));
}

/// One runnable example: the `#` annotation on its own line ABOVE,
/// the command line in status green below (NIGHT-boost-4 owner
/// mandate — the old right-side comments misaligned across examples
/// and read as visual noise; the pair format is enforced here so it
/// cannot drift per section).
pub(crate) fn example(note: &str, cmd: &str) {
    println_safe!("    # {note}");
    println_safe!("    {}", ok(cmd));
}

/// One command synopsis: the usage line in calm grey (NIGHT-hunt-35,
/// the owner's eye-strain call — the white usage lines strained;
/// grammar is context, not content, the same tier law the eagle-eyes
/// footer rides). One helper so every verb's synopsis carries the
/// same indent and the same tier, and the `[options — see Pro mode]`
/// pointer token rides the same law on every flag-owning verb —
/// the synopsis teaches the grammar and points, Pro mode owns every
/// flag's spelling.
fn synopsis(line: &str) {
    println_safe!("  {}", grey(line));
}

/// One target grammar row (NIGHT-hunt-39 peak extension, owner
/// approved): the target-form token — a placeholder shape
/// (<process_name>, <cgroup_id>, <a>::<b>::<c>), the cg:<cgroup_id>
/// display prefix — renders in the calm-grey grammar tier the flag
/// spellings and synopses ride; the description stays default
/// prose. The computed-column twin of help_flags' flag_row: THIS
/// section's description column is 18 — the widest token
/// (<process_name> and cg:<cgroup_id> at 14) plus the two-space
/// indent and gap — computed here so the column cannot drift per
/// row, and the concrete examples after the span (brave, 73386)
/// stay content, not grammar. The grey span covers the token
/// exactly, so piped output keeps its plain bytes.
fn target_row(indent: &str, token: &str, desc: &str) {
    let pad = 18usize.saturating_sub(indent.len() + token.len()).max(1);
    println_safe!("{indent}{}{}{}", grey(token), " ".repeat(pad), desc);
}

// ── The help verb (night-focus-2, P6-a) ─────────────────────────
//
// `zelynic help` was a dead end for the muscle memory every clap
// tool trains: the single-tier surface (NIGHT-improve-3) disabled
// clap's auto help subcommand, and the redirect tip answered with
// "run 'zelynic --help'" — a deliberate detour the owner has now
// retired (the P6 approval): cargo, docker and gh all ship `help`
// and `help <verb>`. The verb rides the house's own surfaces: bare,
// the exact bytes `--help` prints; with a topic, the exact bytes
// that verb's `--help` prints (the same local-help render the error
// bridge's `-h` door runs, styles and 16-rung mapping included);
// unknown topic, the usage-class exit-2 block with the vocabulary
// named.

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
    use clap::error::{ContextKind, ContextValue, ErrorKind};
    use clap::CommandFactory;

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
        print_help();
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
