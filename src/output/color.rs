// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The brand tier — capability detection and every color escape
//! zelynic renders (split from the output root by NIGHT-boost-5, the
//! display.rs precedent for the owner's 500-line cap).
//!
//! Ported from the cosmostrix output contract (owner branding rule):
//! the zelynic brand color is purple #A855F7 (168,85,247), rendered in
//! whatever color depth the terminal actually supports:
//!
//! | Capability | Detection | Brand purple encoding |
//! |---|---|---|
//! | TrueColor | `COLORTERM=truecolor/24bit`, `TERM` contains `-direct`/`-truecolor`, or `TERM` carries a truecolor-native name (alacritty, kitty, ghostty, wezterm, foot, contour) | `ESC[38;2;168;85;247m` |
//! | Color256 | `TERM` contains `256color` | `ESC[38;5;135m` (closest xterm-256 cube match) |
//! | Color16 | `TERM` set but unrecognized | `ESC[35m` (magenta) |
//! | Mono | `NO_COLOR`, `CLICOLOR=0`, or not a TTY (unless `CLICOLOR_FORCE=1`) | plain text |
//!
//! Owner color contract (NIGHT-hunt-5, cosmostrix S-master-HUNT-5
//! lineage): error = red #FF5A5A, warning = yellow #FFEB3C, brand =
//! purple #A855F7. Suggestion lines on the CLI error lane used to
//! ride the crystal-white tier #DCEBFF — NIGHT-improve-73 moved the
//! labeled renderer's passive tips ("tip:", "hint:", did-you-mean,
//! possible-value lists) to the calm-grey tier #8B8B8B, the same
//! value the clap surface paints its `tip:` labels and suggestion
//! candidates with, so an advisory line reads as ONE tier on both
//! error surfaces. The crystal-white tier stays live for the
//! status-frame contracts that wrap runnable commands directly
//! (display.rs stale lines, recover.rs action lines).
//! Status green (#50FA7B) stays for affirmative verdicts and the
//! runnable-tip tier (NIGHT-dinner-12).
//!
//! NIGHT-dinner-12 (the owner's green-suggestion call): a tip that
//! QUOTES a command to run (`'zelynic list-apps'`) renders in the
//! status-green "this is what you type" tier instead of white — the
//! classification lives in [`super::labeled`] (`is_runnable_tip_line`),
//! the tier semantic is the same one NIGHT-boost-4 gave every
//! `--help` example line.
//!
//! NIGHT-boost-18: the five THEMEABLE slots (brand, ok, warn, hot,
//! grey) route through the active theme in [`super::theme`] — the
//! eagle-eyes monitor cycles it with `t`, and the default
//! (netrunner) is byte-identical to the constants this file carried
//! before themes existed. Error red and suggestion white stay
//! hardwired: they belong to the CLI error surface, which never
//! themes.
//!
//! NIGHT-boost-23: the ladder's auto-fallback is the default, and
//! `--color-mode` (0/16/8|256/24|32, the cosmostrix grammar) forces
//! a depth when the environment's truecolor claim does not survive
//! contact with the terminal — see the forced-capability block below.

use std::io::IsTerminal;
use std::sync::OnceLock;

/// Brand purple RGB: #A855F7 (168,85,247) — cosmostrix branding format.
///
/// Source of truth for the brand color. The TrueColor escape in
/// [`brand_open`] encodes these exact values; the 256-color fallback
/// uses index 135 (16 + 36*3 + 6*1 + 5, the closest cube match); the
/// 16-color fallback is magenta (35).
#[cfg(test)] // referenced in tests; kept as source-of-truth documentation
pub const BRAND_PURPLE_RGB: (u8, u8, u8) = (168, 85, 247);

/// Status green RGB: #50FA7B (80,250,123) — affirmative verdicts and
/// the eagle-eyes rank-3+ tier (NIGHT-boost-14). 256-color fallback:
/// index 84 (cube match 16 + 36*1 + 6*5 + 2).
#[cfg(test)] // referenced in tests; kept as source-of-truth documentation
const OK_RGB: (u8, u8, u8) = (80, 250, 123);

/// Error red RGB: #FF5A5A (255,90,90) — cosmostrix error format.
///
/// 256-color fallback: index 203. Kept readable on black terminals.
#[cfg(test)] // referenced in tests; kept as source-of-truth documentation
const ERROR_RGB: (u8, u8, u8) = (255, 90, 90);

/// Warning yellow RGB: #FFEB3C (255,235,60) — cosmostrix warning format.
/// 256-color fallback: index 220 (brightest visible yellow — visibility
/// wins over exact match at 256 depth).
#[cfg(test)] // referenced in tests; kept as source-of-truth documentation
const WARN_RGB: (u8, u8, u8) = (255, 235, 60);

/// Suggestion crystal-white RGB: #DCEBFF (220,235,255) — the
/// status-frame contract tier (NIGHT-hunt-5): the direct
/// [`suggestion`] wrappers (display.rs stale lines, recover.rs action
/// lines) render runnable commands in it. The labeled error lane's
/// passive tips ride the grey tier since NIGHT-improve-73 — same
/// value as clap's `valid`. 256-color fallback: index 255 (nearest
/// near-white). Color16 fallback:
/// bright white (97) — the aixterm bright slot, universally supported;
/// the normal 37 can render dim gray and blur suggestions into body text.
#[cfg(test)] // referenced in tests; kept as source-of-truth documentation
const SUGGESTION_RGB: (u8, u8, u8) = (220, 235, 255);

/// Champion red RGB: #FF3B30 (255,59,48) — the eagle-eyes rank-1 tier
/// (NIGHT-boost-5).
///
/// Distinct from the softer error red #FF5A5A on purpose: the
/// leaderboard's top consumer is heat, not failure — the app that ate
/// the most this session wears the crown, and the crown is its own
/// color. 256-color fallback: index 196 (the pure-red cube corner —
/// visibility wins over exact match, the warn-yellow precedent).
/// Color16 fallback: bright red (91), the aixterm bright slot.
#[cfg(all(test, feature = "ebpf"))] // referenced by the champion pin; source-of-truth documentation
const HOT_RGB: (u8, u8, u8) = (255, 59, 48);

/// Calm grey RGB: #8B8B8B (139,139,139) — the subordinate tier
/// (NIGHT-boost-14): eagle-eyes subprocess usage lines, every footer
/// line except the copyright, and — since NIGHT-hunt-35 — every
/// --help command synopsis (the owner's eye-strain call). Dimmer
/// than the data it annotates; no eye strain. 256-color fallback:
/// index 245 (the nearest grey-ramp rung). Color16 fallback: bright
/// black (90), the palette's only honest grey.
#[cfg(test)] // referenced by the grey pin (both lanes now); source-of-truth documentation
const GREY_RGB: (u8, u8, u8) = (139, 139, 139);

/// Terminal color capability, detected once and cached for the process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ColorCapability {
    /// No color support — plain text, no ANSI escapes.
    Mono,
    /// Basic 16-color ANSI palette (VT100 era).
    Color16,
    /// xterm 256-color palette (RGB cube + grayscale).
    Color256,
    /// 24-bit truecolor (16.7 million colors).
    TrueColor,
}

/// Terminal names that are truecolor-native even when `COLORTERM` is
/// stripped (SSH hops, sudo, some session managers). Mirrors the
/// cosmostrix detection list.
const TRUECOLOR_TERM_HINTS: &[&str] = &[
    "alacritty",
    "xterm-kitty",
    "xterm-ghostty",
    "wezterm",
    "foot",
    "contour",
];

/// Detect the terminal's color capability from environment variables.
///
/// Probe order: a forced `--color-mode` (NIGHT-boost-23) -> `NO_COLOR`
/// -> `CLICOLOR=0` -> TTY check (stderr, unless
/// `CLICOLOR_FORCE=1`) -> `COLORTERM` -> `TERM` suffixes -> truecolor
/// native names -> `256color` -> `dumb`/empty -> Color16 default.
fn detect_capability() -> ColorCapability {
    // The forced override outranks every probe (NIGHT-boost-23): a
    // terminal whose environment lies about truecolor needs the
    // legacy ladder NOW, not after the env walk agrees with the lie.
    if let Some(forced) = FORCED.get() {
        return *forced;
    }

    if std::env::var_os("NO_COLOR").is_some() {
        return ColorCapability::Mono;
    }

    if matches!(std::env::var("CLICOLOR").ok().as_deref(), Some("0")) {
        return ColorCapability::Mono;
    }

    let force = matches!(std::env::var("CLICOLOR_FORCE").ok().as_deref(), Some("1"));
    if !force && !std::io::stderr().is_terminal() {
        return ColorCapability::Mono;
    }

    let colorterm = std::env::var("COLORTERM")
        .unwrap_or_default()
        .to_ascii_lowercase();
    if colorterm.contains("truecolor") || colorterm.contains("24bit") {
        return ColorCapability::TrueColor;
    }

    let term = std::env::var("TERM")
        .unwrap_or_default()
        .to_ascii_lowercase();
    if term.contains("-direct") || term.contains("-truecolor") {
        return ColorCapability::TrueColor;
    }
    if TRUECOLOR_TERM_HINTS.iter().any(|h| term.contains(h)) {
        return ColorCapability::TrueColor;
    }
    if term.contains("256color") {
        return ColorCapability::Color256;
    }
    if term == "dumb" || term.is_empty() {
        // NIGHT-improve-73: CLICOLOR_FORCE=1 promised colors even when
        // piped (the env contract in the output module docs) — a
        // probe-dead TERM must not veto the force. Color16 is the
        // floor: the classic palette renders on every terminal back
        // to VT100, so the forced lane never garbles and never lands
        // Mono.
        if force {
            return ColorCapability::Color16;
        }
        return ColorCapability::Mono;
    }

    ColorCapability::Color16
}

/// Get the cached color capability. The environment probe runs at most
/// once per process (memoized in a `OnceLock`).
pub(crate) fn capability() -> ColorCapability {
    static CAP: OnceLock<ColorCapability> = OnceLock::new();
    *CAP.get_or_init(detect_capability)
}

// ── The forced-capability override (NIGHT-boost-23) ────────────────────────
//
// The auto-fallback ladder is the DEFAULT: every slot renders at the
// depth the environment probe reports, and the theme table carries
// all three encodings so the fallback is one match arm, not a
// re-render. But env probes cannot VERIFY rendering — the classic
// liar is an inherited COLORTERM (SSH SendEnv into a terminal that
// is not truecolor, tmux passthrough without Tc): the environment
// says truecolor, the terminal garbles the RGB escapes. The
// --color-mode flag (the cosmostrix contract) is the escape hatch:
// force the legacy depth the terminal actually honors, and every
// surface — CLI errors, help, the monitor's frame and gradient —
// answers to one ladder depth.

/// The process-global forced capability, seeded by `main` right
/// after argument parse (before any output renders). `None` until
/// then: auto detection is the default.
static FORCED: OnceLock<ColorCapability> = OnceLock::new();

/// Parse a `--color-mode` value (the cosmostrix grammar): `0` mono,
/// `16` classic palette, `8`/`256` xterm cube, `24`/`32` truecolor.
///
/// Pure — no global state, no environment reads — so the grammar is
/// pinned without disturbing the capability cache other tests
/// already populated.
pub fn parse_color_mode(value: &str) -> Result<ColorCapability, String> {
    match value.trim() {
        "0" => Ok(ColorCapability::Mono),
        "16" => Ok(ColorCapability::Color16),
        "8" | "256" => Ok(ColorCapability::Color256),
        "24" | "32" => Ok(ColorCapability::TrueColor),
        other => Err(format!(
            "invalid --color-mode '{other}' (allowed: 0 mono, 16 palette, 8/256 cube, 24/32 \
             truecolor)"
        )),
    }
}

/// Seed the forced capability. Called once by `main` after parsing
/// `--color-mode`; the first set wins and later calls are ignored —
/// the flag is parsed exactly once, and the capability cache stays a
/// single-writer contract.
pub fn set_forced_capability(cap: ColorCapability) {
    let _ = FORCED.set(cap);
}

// ── Capability-aware escape sequences ──────────────────────────────────────
//
// The five themeable slots route through the ACTIVE theme
// (NIGHT-boost-18); error red and suggestion white stay hardwired
// below — the CLI error surface never themes.

/// Brand open sequence for the active theme, capability-aware.
#[must_use]
pub fn brand_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Brand, false)
}

/// Bold brand open sequence for the active theme, capability-aware.
#[must_use]
pub fn brand_bold_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Brand, true)
}

/// Status green open sequence for the active theme (regular weight),
/// capability-aware.
#[must_use]
pub fn ok_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Ok, false)
}

/// Bold status green open sequence for the active theme,
/// capability-aware.
#[must_use]
pub fn ok_bold_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Ok, true)
}

/// Error red open sequence (regular weight), capability-aware.
#[must_use]
pub fn error_open() -> &'static str {
    match capability() {
        ColorCapability::TrueColor => "\x1b[38;2;255;90;90m",
        ColorCapability::Color256 => "\x1b[38;5;203m",
        ColorCapability::Color16 => "\x1b[31m",
        ColorCapability::Mono => "",
    }
}

/// Bold error red open sequence, capability-aware.
#[must_use]
pub fn error_bold_open() -> &'static str {
    match capability() {
        ColorCapability::TrueColor => "\x1b[1;38;2;255;90;90m",
        ColorCapability::Color256 => "\x1b[1;38;5;203m",
        ColorCapability::Color16 => "\x1b[1;31m",
        ColorCapability::Mono => "",
    }
}

/// Warning yellow open sequence for the active theme (regular
/// weight), capability-aware.
///
/// Used by the labeled warning renderer (ebpf-gated call sites).
#[cfg(feature = "ebpf")]
#[must_use]
pub fn warn_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Warn, false)
}

/// Bold warning yellow open sequence for the active theme,
/// capability-aware.
#[must_use]
pub fn warn_bold_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Warn, true)
}

/// Suggestion crystal-white open sequence, capability-aware.
///
/// The status-frame contract tier (NIGHT-hunt-5): the surfaces that
/// wrap a runnable command directly (display.rs stale lines,
/// recover.rs action lines) render through here. The labeled error
/// lane's passive tips ride the grey tier instead (NIGHT-improve-73,
/// matching clap's `valid` grey), and runnable tips inside a labeled
/// block go green (NIGHT-dinner-12) — see
/// [`super::labeled::is_runnable_tip_line`].
// The wrapper rides the ebpf gate with its callers (display.rs, recover.rs
// — both ebpf-gated): the dormant lane's strict build would count the
// ungated wrapper dead code.
#[cfg(feature = "ebpf")]
#[must_use]
pub fn suggestion_open() -> &'static str {
    match capability() {
        ColorCapability::TrueColor => "\x1b[38;2;220;235;255m",
        ColorCapability::Color256 => "\x1b[38;5;255m",
        ColorCapability::Color16 => "\x1b[97m",
        ColorCapability::Mono => "",
    }
}

/// Reset sequence (closes any open color/style). No-op in Mono mode so
/// piped output never carries stray escape bytes.
#[must_use]
pub fn reset() -> &'static str {
    match capability() {
        ColorCapability::Mono => "",
        _ => "\x1b[0m",
    }
}

// ── Color application helpers ──────────────────────────────────────────────
//
// Every wrapper routes through [`wrap_single_line`]: Mono resolves
// inside the capability-aware open/reset sequences (both empty), so
// a Mono host gets the plain message with no escape concatenation
// and no allocation of style bytes that would never render.

/// The single-line wrap choke point (night-dragon-maintenance-8).
///
/// ONE enforcement seat for the contract every wrapper shares: `msg`
/// must be a SINGLE line. A color wrap around a multi-line string
/// opens one SGR span that paints every line after the first with it
/// — the named incident is the `-V` version report, whose whole
/// six-line build-facts body rode one grey wrap and rendered grey
/// below the description on every TTY (the estate siblings —
/// zejtron, zylaxion, cosmostrix — print their build facts in the
/// default terminal color). Per-line coloring is the caller's
/// discipline: split the lines, wrap each, join. Debug builds (the
/// test battery included) panic with this reason; release builds
/// keep zero added cost.
#[inline]
fn wrap_single_line(open: &str, msg: &str) -> String {
    debug_assert!(
        !msg.contains('\n'),
        "color helpers wrap single lines only — a multi-line msg paints every line after the first with it (night-dragon-maintenance-8, the -V body field report); split the lines and wrap each"
    );
    format!("{}{msg}{}", open, reset())
}

/// Wrap `msg` in bold brand purple. Plain text when color is off.
#[must_use]
pub fn brand_bold(msg: &str) -> String {
    wrap_single_line(brand_bold_open(), msg)
}

/// The into-twin of [`brand_bold`] (night-frontier-Z11, the frame
/// render's allocation ladder): the same bytes into a caller-owned
/// buffer — the frame path's flat brand wraps stop owning a fresh
/// String per row. The multi-line debug guard rides along. The
/// ebpf gate is the render tree's own (its only callers).
#[cfg(feature = "ebpf")]
pub fn brand_bold_into(out: &mut String, msg: &str) {
    debug_assert!(
        !msg.contains('\n'),
        "color helpers wrap single lines only — a multi-line msg paints every line after the first with it (night-dragon-maintenance-8, the -V body field report); split the lines and wrap each"
    );
    out.push_str(brand_bold_open());
    out.push_str(msg);
    out.push_str(reset());
}

/// Wrap `msg` in brand purple (regular weight). Plain text when color is off.
#[must_use]
pub fn brand(msg: &str) -> String {
    wrap_single_line(brand_open(), msg)
}

/// Wrap `msg` in status green (regular weight). Plain text when color
/// is off.
///
/// NIGHT-boost-4: the `--help` example tier — every runnable example
/// line renders green (the "this is what you type" tier), one step
/// below the bold purple section headings in the visual hierarchy.
#[must_use]
pub fn ok(msg: &str) -> String {
    wrap_single_line(ok_open(), msg)
}

/// Wrap `msg` in bold status green. Plain text when color is off.
#[must_use]
pub fn ok_bold(msg: &str) -> String {
    wrap_single_line(ok_bold_open(), msg)
}

/// Wrap `msg` in error red (regular weight). Plain text when color is off.
#[must_use]
pub fn error(msg: &str) -> String {
    wrap_single_line(error_open(), msg)
}

/// Wrap `msg` in bold error red. Plain text when color is off.
#[must_use]
pub fn error_bold(msg: &str) -> String {
    wrap_single_line(error_bold_open(), msg)
}

/// Wrap `msg` in warning yellow (regular weight). Plain text when color is off.
#[cfg(feature = "ebpf")]
#[must_use]
pub fn warn(msg: &str) -> String {
    wrap_single_line(warn_open(), msg)
}

/// Wrap `msg` in bold warning yellow. Plain text when color is off.
#[must_use]
pub fn warn_bold(msg: &str) -> String {
    wrap_single_line(warn_bold_open(), msg)
}

/// Wrap `msg` in suggestion crystal white. Plain text when color is off.
// Same ebpf gate as [`suggestion_open`] — its only callers.
#[cfg(feature = "ebpf")]
#[must_use]
pub fn suggestion(msg: &str) -> String {
    wrap_single_line(suggestion_open(), msg)
}

// ── Champion tier (NIGHT-boost-5; NIGHT-boost-14 calmed it) ─────────────
//
// The eagle-eyes leaderboard's traffic-light tiers, all STATIC (the
// owner's eye-strain call): rank 1 champion red, rank 2 warn yellow,
// rank 3 and below status green — no animation anywhere.

/// Champion red open sequence for the active theme, capability-aware.
#[cfg(feature = "ebpf")]
#[must_use]
pub fn hot_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Hot, false)
}

// ── Grey tier (NIGHT-boost-14) ────────────────────────────────────────
//
// The subordinate tier: eagle-eyes subprocess usage lines and every
// pinned-footer line except the purple copyright — and, since
// NIGHT-hunt-35, every --help command synopsis (the owner's
// eye-strain call: the white usage lines under the purple headings
// became the grey grammar tier), and since NIGHT-hunt-39 every flag
// spelling on that reference too — table columns and inline
// mentions alike (the owner's mandate: flags are grammar; the span
// covers the spelling exactly, so piped bytes never move). The
// hunt-39 peak extension (owner approved) carries the tier past
// the reference: the help's target-form tokens (help.rs
// target_row), the error-lane footer's --help spelling
// (cli/ux.rs), and clap's suggestion candidates (cli/styles.rs
// valid rides the same #8B8B8B — the 245 rung at 256 depth,
// clap's own escape per env) — grammar is grey wherever it
// appears. The tier
// therefore paints in EVERY build flavor, not just the eagle-eyes
// graph. Grey says "context, not content".

/// Calm grey open sequence for the active theme, capability-aware.
#[must_use]
pub fn grey_open() -> &'static str {
    super::theme::escape(super::theme::Slot::Grey, false)
}

/// Wrap `msg` in calm grey. Plain text when off.
#[must_use]
pub fn grey(msg: &str) -> String {
    wrap_single_line(grey_open(), msg)
}

// ── the pooled painter (night-frontier-Z4) ────────────────────────
// The frame pool's paint half: the same bytes [`wrap_single_line`]
// returns, painted onto a caller-owned String instead of allocating
// one. The no-color capability paints nothing — the same plain text
// the wrappers return there.

/// Paint `msg` in place: `open` opens at byte 0, the reset closes at
/// the end; a no-op when `open` is empty (the plain-text capability —
/// the wrappers' exact bytes, minus the per-call String).
// Same ebpf gate as [`warn`] — its only callers ride the frame tree.
#[cfg(feature = "ebpf")]
pub fn paint_in_place(msg: &mut String, open: &str) {
    if !open.is_empty() {
        msg.insert_str(0, open);
        msg.push_str(reset());
    }
}

// NIGHT-boost-23: the color pins live under the single test/ tree
// (cosmostrix Pattern C), #[path]-wired across trees exactly like the
// theme pins — the color-mode grammar pushed this file past the LOC
// cap the same way boost-15 pushed format.rs.
#[cfg(test)]
#[path = "../../test/output/color_tests.rs"]
mod color_tests;
