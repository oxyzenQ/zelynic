// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Capability-aware terminal output — the zelynic output layer.
//!
//! Module map (NIGHT-boost-5 split, the display.rs precedent for the
//! owner's 500-line cap):
//! - [`color`] — the brand tier: capability detection + every escape
//!   builder and wrapper (purple brand, green ok, red error, yellow
//!   warn, crystal-white suggestion, calm grey, signature footer
//!   colors)
//! - [`theme`] — the eagle-eyes theme catalog (NIGHT-boost-18): six
//!   palettes cycled with t/T inside the live monitor; the default
//!   (netrunner) is byte-identical to the pre-theme constants
//! - [`labeled`] — labeled error/warning stderr lines
//! - [`sanitize`] — comm sanitization
//! - [`width`] — display-width measurement and budgeting (NIGHT-lts-1:
//!   the CJK/fullwidth glyph class renders two columns per char —
//!   every budget that renders untrusted text routes through it)
//! - this root — the broken-pipe-safe print macros, the JSON print
//!   primitive, and the signature footer text
//!
//! Owner branding rule (ported from the cosmostrix output contract):
//! the zelynic brand color is purple #A855F7 (168,85,247), rendered
//! in whatever color depth the terminal actually supports — the full
//! capability table lives in the [`color`] module docs.
//!
//! Color is ALWAYS on for terminals — there is no `--no-color` CLI
//! flag (NIGHT-hunt-5 owner mandate: purple is branding, branding has
//! no opt-out). The standard env vars remain the only control
//! surface, exactly like cosmostrix, `bat`, `fd`, and `ripgrep`:
//! - `NO_COLOR` (https://no-color.org/) disables all colors.
//! - `CLICOLOR=0` disables colors.
//! - `CLICOLOR_FORCE=1` forces colors even when piped.
//! - Colors are stripped when stderr is not a TTY.
//!
//! Every user-facing print goes through the broken-pipe-safe macros
//! [`println_safe!`] / [`eprintln_safe!`] / [`eprint_safe!`]: Rust
//! ignores SIGPIPE, so a
//! piped reader exiting early (`zelynic --help | head -2`) turns
//! `println!` into a panic with exit 101. The safe macros discard the
//! write error instead — the report is truncated at the pipe boundary
//! and the process exits with its intended code, standard Unix CLI
//! behavior for closed readers.

mod color;
pub(crate) mod theme;
// NIGHT-dinner-30: the terminal-following background moved out of
// theme.rs when the twelfth palette pushed it to the LOC cap — a
// sibling concern (OSC 11 follow), not theme state.
pub(crate) mod terminal_bg;
// NIGHT-improve-41: the chroma dragon engine — the OKLab polar
// color math ported from cosmostrix's chroma_dragon_engine (the
// monitor's gradient quality core). Its only consumer is the
// ebpf-gated border rails; the pure-math pins run in both lanes
// (cfg(test) compiles the module for the dormant lane's test run
// too, the theme discipline).
#[cfg(any(feature = "ebpf", test))]
pub(crate) mod chroma;

// The `*_open()` escape builders stay color-internal: the wrapper
// functions below are the crate's entire color API surface (nothing
// outside the output layer ever assembles its own escape bytes) —
// with one NIGHT-boost-20 exception: the eagle-eyes border gradient
// interpolates the ACTIVE theme's brand RGB per row, so it borrows
// the capability probe (never escapes: it builds its own ramp).
pub use color::{brand, brand_bold, error, error_bold, ok, ok_bold, warn_bold};
// night-frontier-Z11: the frame render's into-twin faces - the ebpf
// tree's own (the plain CLI build carries no callers).
#[cfg(feature = "ebpf")]
pub use color::{brand_bold_into, reset};
// `suggestion` rides the ebpf gate its call sites wear (display.rs stale
// lines, recover.rs action lines — the NIGHT-dinner-12 white tier): the
// dormant lane's strict build (-D warnings) counts the ungated re-export
// of a binary crate as an unused import, the same law that gates the
// wrapper pair itself (NIGHT-improve-75 session, the bdaab27 red).
#[cfg(feature = "ebpf")]
pub use color::suggestion;
// The capability re-export serves the eagle-eyes border gradient
// (render/border.rs, ebpf-gated — NIGHT-boost-20) and — since
// NIGHT-improve-73 — the clap error bridge (cli/ux.rs, every build
// flavor): the bridge renders clap's styled error through the same
// capability ladder every other surface answers to, so the type and
// the probe must be reachable in the dormant lane too.
pub(crate) use color::{ColorCapability, capability};
// NIGHT-hunt-35: grey left the eagle-eyes graph — the --help command
// synopses paint it in every build flavor (half-life included).
pub use color::grey;
#[cfg(feature = "ebpf")] // champion + warn tiers live under the eagle-eyes graph
pub use color::warn;
pub use color::{parse_color_mode, set_forced_capability};

// ── Broken-pipe-safe println/eprintln (cosmostrix contract) ────────────────
//
// Rust ignores SIGPIPE by default, so when the user pipes a report into
// head/jq/grep and the reader exits early, println!/eprintln! panic on
// EPIPE with exit 101 (verified live on zelynic: `zelynic --help |
// head -2` aborted with 101). The macros below discard the write error
// instead — safe for every reachable output site, including the
// error paths that run while the terminal is being torn down.

/// Like `eprintln!` but never panics on a broken stderr pipe.
macro_rules! eprintln_safe {
        () => {{
                use std::io::Write as _;
                let _ = std::io::stderr().write_fmt(format_args!("\n"));
                let _ = std::io::stderr().flush();
        }};
        ($($arg:tt)*) => {{
                use std::io::Write as _;
                let _ = std::io::stderr().write_fmt(format_args!($($arg)*));
                let _ = std::io::stderr().write_fmt(format_args!("\n"));
                let _ = std::io::stderr().flush();
        }};
}

/// Like `eprint!` but never panics on a broken stderr pipe — and
/// never appends a newline (NIGHT-improve-73: the clap error bridge
/// writes clap's already-newline-terminated render through this
/// macro, so the byte stream matches clap's own `Error::print`
/// exactly).
macro_rules! eprint_safe {
    ($($arg:tt)*) => {{
            use std::io::Write as _;
            let _ = std::io::stderr().write_fmt(format_args!($($arg)*));
            let _ = std::io::stderr().flush();
    }};
}

/// Like `println!` but never panics on a broken/closed stdout pipe.
macro_rules! println_safe {
    () => {{
            use std::io::Write as _;
            let _ = std::io::stdout().write_fmt(format_args!("\n"));
            let _ = std::io::stdout().flush();
    }};
    ($($arg:tt)*) => {{
            use std::io::Write as _;
            let _ = std::io::stdout().write_fmt(format_args!($($arg)*));
            let _ = std::io::stdout().write_fmt(format_args!("\n"));
            let _ = std::io::stdout().flush();
    }};
}

// ── JSON print primitive (NIGHT-boost-3) ────────────────────────────────────
//
// The `--print-json` write path, unified. The five call sites
// (status clean / status stale-pins / status proper / list-apps /
// doctor) previously mixed two renderers: `to_string_pretty` +
// `println_safe!` on two sites (a full pretty document allocated as
// a String, then copied a second time through the format machinery)
// and ad-hoc `json!` + Display on three. Every site now rides the
// one primitive below.

/// Print one JSON document line to stdout as a single compact line
/// plus the NDJSON newline.
///
/// Contract (NIGHT-boost-3, owner mandate "optimize json print";
/// hardened by night-dragon-maintenance-T1 (s), and rewritten onto
/// the hand-written lane by (S1)):
/// - compact single line — the machine-first format. One document
///   per invocation, `jq`-ready and NDJSON-friendly; pretty-printing
///   belongs to the consumer (`... | jq '.'`), not the producer.
/// - the argument is the document itself — one already-compact JSON
///   line composed by the lane's own `write_json`/`to_json` pair
///   (crate::json's shared escape law, no serde in the graph). With
///   the derive stack gone, the former grammar-violation class (a
///   `Serialize` impl emitting a non-string map key) is structurally
///   dead: the tree cannot represent it, and the debug-only sink
///   preflight it forced is retired with it — the writer fns are
///   plain reviewable code whose bytes the pins hold exactly.
/// - broken-pipe-safe — write errors are discarded exactly like
///   [`println_safe!`], so a piped reader exiting early truncates
///   the document instead of panicking the process.
/// - one shape law — the document bytes, then the trailing newline,
///   then the flush. The newline can never precede a document (the
///   old serialization-failure law's surviving half: a lane that
///   fails before handing this primitive its bytes fails whole —
///   no partial document gets the newline that makes it look
///   complete).
pub fn print_json(document: &str) {
    let mut out = std::io::stdout().lock();
    write_json_line(&mut out, document);
}

/// The one JSON write path, generic over the destination so the pins
/// can assert the exact bytes (and the newline law) without
/// capturing the process stdout. Callers own the lock; this function
/// owns the shape: the document bytes straight into the writer, then
/// the NDJSON newline, then the flush — io errors discarded (the
/// broken-pipe discipline above).
fn write_json_line<W: std::io::Write>(out: &mut W, document: &str) {
    let _ = out.write_all(document.as_bytes());
    let _ = out.write_all(b"\n");
    let _ = out.flush();
}

/// One labeled field row of a banner report
/// (night-dragon-maintenance-1, the masterclass UX-consistency
/// law): the doctor's geometry — a two-space indent and the
/// label (colon included) left-padded so the value column
/// always starts at column 14. Every banner field surface
/// (doctor, recover, update check, the pin block) renders
/// through this primitive instead of hand-aligned literals,
/// so the four surfaces can never drift apart silently, and a
/// future label longer than the column degrades gracefully
/// (one space after the longest label, never swallowed
/// whitespace).
#[must_use]
pub fn field(label: &str, value: &str) -> String {
    format!("  {:<11} {}", label, value)
}

/// The signature footer (NIGHT-boost-5; simplified by
/// NIGHT-boost-19): the build stamp every flagship surface signs its
/// work with — `zelynic status` prints it under the table, the
/// eagle-eyes monitor carries it as the bottom line of every frame
/// (bottom-left, the owner's contract). `v<version> (<commit>) by
/// oxyzenQ` — the version rides the crate manifest and the commit
/// hash rides the `GIT_HASH` env build.rs injects from
/// `git rev-parse --short HEAD` (with rerun-if-changed on .git/HEAD,
/// so the stamp can never go stale the way a hardcoded literal
/// would); brand purple because the signature IS the brand mark
/// (NIGHT-hunt-5: purple is branding, and this line is the
/// engraving). Night-pro-1: the engraving renders the compact
/// identity core — the contact address the authors layer now carries
/// rides the Copyright line only, and the frame footer keeps its
/// column-width contract.
#[must_use]
#[cfg(feature = "ebpf")] // every flagship surface lives under the ebpf graph
pub fn signature_footer() -> &'static str {
    // night-frontier-Z13 stage 4b: the engraving is process-constant
    // (the version, the build stamp, and the materialized identity
    // core never change once materialized), so it materializes ONCE
    // into a static seat and every frame's footer push_str reads it.
    // The engraving's per-frame format! + brand heap events are gone:
    // the output layer's identity seat was the last per-frame
    // allocation the footer's pooled row still paid.
    static SIGNATURE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SIGNATURE.get_or_init(|| {
        color::brand(&format!(
            // night-signature-advanced-1: the engraving materializes from
            // the masked provenance layers — the former plaintext
            // "by oxyzenQ" literal was a greppable identity seat in every
            // artifact. night-pro-1: the compact identity core, not the
            // contact-addressed authors string.
            "v{} ({}) by {}",
            env!("CARGO_PKG_VERSION"),
            option_env!("GIT_HASH").unwrap_or("unknown"),
            crate::info::materialized_identity_core()
        ))
    })
}

#[cfg(test)]
#[path = "../../test/output/field_tests.rs"]
mod field_tests;
mod labeled;
#[cfg(test)]
#[path = "../../test/output/print_json_tests.rs"]
mod print_json_tests;
mod sanitize;
// The width discipline's consumers (render tree, border, list-apps)
// all live under the ebpf feature graph — the same gate the grey/
// hot/warn wrappers carry (a featureless binary renders no tables).
#[cfg(feature = "ebpf")]
mod width;

pub use labeled::eprintln_error_labeled;

// The diagnostic trace lane (night-dragon-maintenance-xenric-1): the
// -v one-liners on stderr — the zejtron verbose law, one door, one
// static flag, no bool threading. Declared after the safe print
// macros (the textual macro scope, the spinner placement law).
// Gated like the chroma engine: every trace call site lives under
// the ebpf graph (the dormant lane's refusal paths print no trace),
// and CI's -D warnings makes a featureless compile of it a hard
// error — the test lane keeps it compiled for the flag pins.
#[cfg(any(feature = "ebpf", test))]
pub mod verbose;

// night-dragon-maintenance-4: the loading indicator — the live
// elapsed/total spinner for the surfaces that hold (the depth
// report's traffic-focus window; the monitor boot owns the
// alt-screen loading frame instead, NIGHT-boost-25). Gated like the
// width tier above: the one consumer is the ebpf-gated eagle depth
// window, and the dormant (--no-default-features) lane must not
// compile dead code — CI's workflow-level RUSTFLAGS -D warnings
// turns that into a hard error the local gate never sees.
// night-ux-orion-1: the loading lane's machine and its style seat —
// the doctor's plain-build sweep rides it too, so the module is
// ungated (std only; the capture spinner below keeps its own gate —
// its one consumer is the ebpf-gated eagle depth window, and the
// dormant (--no-default-features) lane must not compile dead code,
// the same CI -D warnings law).
pub(crate) mod loading;
pub(crate) use loading::{Loader, Style};
#[cfg(feature = "ebpf")]
pub(crate) mod spinner;
#[cfg(feature = "ebpf")]
pub(crate) use spinner::Spinner;

#[cfg(feature = "ebpf")]
pub use color::{brand_open, grey_open, hot_open, ok_open, paint_in_place, warn_open};
#[cfg(feature = "ebpf")]
pub use labeled::eprintln_warn_labeled;
pub use sanitize::sanitize_comm;
#[cfg(feature = "ebpf")]
pub use width::{
    char_width, colored_display_width, display_width, fit_colored_to_width, fit_to_width,
    fit_to_width_into, pad_colored_to_width, pad_to_width,
};
