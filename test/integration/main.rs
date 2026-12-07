// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Integration tests for zelynic (the cosmic dragon architecture — pure eBPF).
//!
//! One test binary, split by surface (NIGHT-docs-4) so every file
//! stays under the 500-LOC cap that `scripts/gates/check-loc.sh` enforces
//! over `src/**` AND `test/**` (the same navigability rationale as
//! cosmostrix's `src/RULES.md` split policy). Since NIGHT-hunt-17 the
//! whole tree lives under `test/` (cosmostrix Pattern C) and is the
//! single test target declared in Cargo.toml (`autotests = false` —
//! the old `tests/` directory convention is gone for good):
//! - `smoke` — end-to-end surface checks (doctor, version, cycles)
//! - `cli_ux` — flag/error UX contract pins (suggestions, EPIPE)
//! - `help_pins` — `--help` reference drift pins
//! - `help_render_pins` — the reference's render-side pins (example
//!   layout, green tier, the --help-all redirect)
//! - `surface_pins` — command-surface wiring pins (aliases, removals)
//! - `masterclass_pins` — the improve-53 one-verb-per-family
//!   unification's reference contracts (canonical synopses, the
//!   '::' list grammar's discovery path)
//! - `privilege` — the unprivileged contract + validation ladder
//! - `monitor_guard` — the eagle-eyes interactive-stdio refusal pins
//! - `output_hygiene` — the byte-shape law every CLI lane carries
//!   (one terminal newline, no trailing whitespace, no doubled blank
//!   line; night-depth-infra-1)
//! - `architecture_pins` — the cosmic dragon layer-discipline pins
//!   (NIGHT-dinner-15: rootless source-contract pins over src/ —
//!   the cli/terminal/pin/math/sanitizer/mutation single-path rules)
//!
//! These tests run on any Linux system; the enforcement cases that
//! need root + eBPF are `#[ignore]`d or uid-gated inside. Run with:
//! `cargo test --test integration` (add `sudo` for the ignored ones).

use std::process::Command;

// S1: the assertion lens for the JSON surfaces — the binary's own
// hand-written parser, path-included (the file is std-self-contained
// by design, so the black-box harness can share it without linking
// the binary crate). Reachable as `crate::zelynic_json`.
#[path = "../../src/json/parse.rs"]
mod zelynic_json;

mod architecture_pins;
mod cli_ux;
mod help_pins;
mod help_render_pins;
mod masterclass_pins;
mod monitor_guard;
mod output_hygiene;
mod privilege;
mod redirect_pins;
mod smoke;
mod surface_pins;

/// Test helper to run zelynic commands.
fn zelynic_cmd() -> Command {
    let binary = env!("CARGO_BIN_EXE_zelynic");
    let mut cmd = Command::new(binary);
    cmd.env("NO_COLOR", "1");
    cmd
}

/// Effective uid from /proc/self/status (no nix dependency needed in
/// the default feature build): "Uid:\t<real>\t<effective>\t...".
fn euid_is_root() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .map(|l| l.to_string())
        })
        .and_then(|l| l.split_whitespace().nth(1).map(|u| u.to_string()))
        .and_then(|u| u.parse::<u32>().ok())
        == Some(0)
}
