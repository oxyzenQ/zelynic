// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Clap brand styling (cosmostrix contract, NIGHT-hunt-5) — the one
//! place clap's rendered surfaces (usage lines, errors the bridge
//! does not intercept) pick up the brand palette.
//!
//! Purple brand identity: section headings (Usage, Commands, Options)
//! render in bold truecolor purple #A855F7 — the same RGB as the
//! [`crate::output`] brand layer, so every purple element in --help,
//! -V, and errors uses the exact same value. Literals render bold;
//! placeholders stay in the terminal default color.
//!
//! Style harmony (owner mandate): clap's default styles leave error
//! labels plain red and tip/suggestion lines GREEN — hues that disagree
//! with the branded error path (error red #FF5A5A, warn yellow
//! #FFEB3C). These entries align clap's error rendering with the
//! output-layer semantic palette so both surfaces (clap-rendered and
//! ux-rendered) look identical.
//!
//! Ladder obedience (NIGHT-improve-73, the one-color-law contract):
//! the clap surface used to answer only to clap's own auto color
//! probe — `--color-mode 0` killed the ux-rendered half of an error
//! block while the clap-rendered half stayed colored. The bridge in
//! [`crate::cli::ux`] now renders clap's styled error through the
//! SAME capability ladder every other surface answers to (plain
//! render in Mono, escape bytes otherwise), so `--color-mode` governs
//! both halves from the first byte. Depth honesty per rung: Mono
//! renders plain; Color16 swaps in [`clap_styles_16`] (clap cannot
//! speak RGB at a 16-color terminal, and the brand purple would
//! garble); Color256 and TrueColor ride the RGB raw — the 256 rung
//! documents clap's closest speakable encoding (RGB rather than the
//! indexed cube), the same visual hue family the app layer's index
//! approximates.
//!
//! The hunt-39 peak extension (owner approved, the one-line tier
//! decision): `valid` — the style clap paints SUGGESTION CANDIDATES
//! with (a similar argument's '--verbose', a similar subcommand's
//! 'eagle-eyes', the redirect successors 'zelynic --help' /
//! 'strict --all') — rides the calm-grey grammar tier #8B8B8B, the
//! same RGB the output layer's grey slot rides: candidates are
//! typeable grammar, and grammar is grey wherever it appears (the
//! synopsis and flag_spelling law, flag_row). Same color, two
//! escape laws: the output layer parses TERM for depth (the 245
//! rung at 256-color), while clap emits the RGB raw under forced
//! color envs (CLICOLOR_FORCE skips its capability probing) and
//! downgrades on a real terminal itself — the cli_ux pins record
//! each lane's own encoding. The boundaries stay: the typed MISTAKE
//! keeps the invalid yellow, tip PROSE stays default, and VALUES
//! keep their white suggestion tier (the labeled renderer's law —
//! values are content, not grammar).
//!
//! Split out of cli/mod.rs by NIGHT-master-1 when the depth surface's
//! docs pushed the CLI definition past the 500-line cap — same theme,
//! one concern, re-exported so the `#[command(styles = ...)]`
//! attribute resolves unchanged.

use clap::builder::Styles;
use clap::builder::styling::{AnsiColor, Color, Effects, RgbColor, Style};

#[must_use]
pub(crate) fn clap_styles() -> Styles {
    Styles::styled()
        .header(
            Style::new()
                .effects(Effects::BOLD)
                .fg_color(Some(Color::Rgb(RgbColor(168, 85, 247)))),
        )
        .usage(
            Style::new()
                .effects(Effects::BOLD)
                .fg_color(Some(Color::Rgb(RgbColor(168, 85, 247)))),
        )
        .literal(Style::new().effects(Effects::BOLD))
        .placeholder(Style::new())
        .error(
            Style::new()
                .effects(Effects::BOLD)
                .fg_color(Some(Color::Rgb(RgbColor(255, 90, 90)))),
        )
        .valid(Style::new().fg_color(Some(Color::Rgb(RgbColor(139, 139, 139)))))
        .invalid(Style::new().fg_color(Some(Color::Rgb(RgbColor(255, 235, 60)))))
}

/// The 16-color rung of the clap brand styles (NIGHT-improve-73).
///
/// `--color-mode 16` forces the classic palette for every surface;
/// the output layer answers with ANSI 16-color escapes (color.rs's
/// ladder), and this mapping is the clap surface's matching rung —
/// the same slots in the palette the output layer picks: brand
/// purple falls to magenta (35), error red to red (31, bold kept),
/// the valid grey to bright black (90, the palette's only honest
/// grey), and the invalid yellow to yellow (33). The bridge swaps
/// these in when the capability ladder reports Color16, so a forced
/// 16-color terminal never receives RGB bytes from the clap render.
#[must_use]
pub(crate) fn clap_styles_16() -> Styles {
    Styles::styled()
        .header(
            Style::new()
                .effects(Effects::BOLD)
                .fg_color(Some(Color::Ansi(AnsiColor::Magenta))),
        )
        .usage(
            Style::new()
                .effects(Effects::BOLD)
                .fg_color(Some(Color::Ansi(AnsiColor::Magenta))),
        )
        .literal(Style::new().effects(Effects::BOLD))
        .placeholder(Style::new())
        .error(
            Style::new()
                .effects(Effects::BOLD)
                .fg_color(Some(Color::Ansi(AnsiColor::Red))),
        )
        .valid(Style::new().fg_color(Some(Color::Ansi(AnsiColor::BrightBlack))))
        .invalid(Style::new().fg_color(Some(Color::Ansi(AnsiColor::Yellow))))
}
