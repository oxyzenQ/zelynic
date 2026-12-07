// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//
// NIGHT-improve-44: the 600-line cap split — the Cli struct (the
// root invocation: globals, version banner, the help interception)
// lives in root.rs and the Commands enum (the command surface: every
// verb, its flags, the hidden probe pair) in surface.rs, the same
// one-concern-one-module discipline styles.rs and scope.rs set when
// this file crossed the 500 cap twice before. Every consumer import
// resolves identically through the re-exports below: crate::cli::Cli
// and crate::cli::Commands are the paths they always were.
pub(crate) mod argv;
// Night-netrunner-5: the JSON error contract — the {"error", "tip"}
// object every fatal CLI error emits on stdout when the raw argv
// carried --print-json (the usage bridge door in ux.rs and the runtime
// chain door in main.rs, one renderer in json_error.rs).
pub(crate) mod json_error;
// Night-netrunner-5 (the cap split): the redirect family — the
// removed-verb table, the subcommand-to-flag redirect, and the
// hidden-vocabulary filter the ux bridge drives.
pub(crate) mod redirects;
// NIGHT-improve-42: the flag-rescue family, split from ux.rs at the
// 500-line cap — the tables and matchers that decide WHAT to suggest
// (top-level authorities, cross-tool vocabulary, the
// shadowed-suggestion rescue); ux.rs owns the enrichment chain and
// the rendering.
pub(crate) mod rescue;
pub(crate) mod styles;
pub(crate) mod suggestion;
pub(crate) mod tips;
pub(crate) mod ux;

// The split halves of this file's former body, wired back as one
// surface: the struct the Parser derives, and the enum it feeds.
mod root;
pub use root::Cli;
mod surface;
pub use surface::Commands;

// The clap brand-styling block lives in cli/styles.rs since
// NIGHT-master-1 (the depth surface's docs pushed this file past the
// 500-line cap) — one theme, one concern, re-exported for the
// `#[command(styles = ...)]` attribute below. clap_styles_16 is the
// 16-color rung the error bridge swaps in (NIGHT-improve-73).
pub(crate) use styles::{clap_styles, clap_styles_16};

// The --print-json scope contract lives in cli/scope.rs since
// NIGHT-private-research-3 (the --focus field's docs pushed this file
// past the cap again) — same split discipline, same re-export shape:
// every consumer import resolves identically.
mod scope;
pub(crate) use scope::{command_honors_print_json, warn_print_json_scope};

// NIGHT-boost-24: the --print-json scope pins live under the single
// test/ tree (cosmostrix Pattern C), #[path]-wired exactly like the
// argv and ux tests.
#[cfg(test)]
#[path = "../../test/cli/print_json_tests.rs"]
mod print_json_tests;
