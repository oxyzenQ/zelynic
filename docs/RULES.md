<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# zelynic Project Rules

## Source Tree Layout

### src/ root single-file policy (NIGHT-blade-15)

- `src/` root contains exactly ONE `.rs` file: `main.rs` (plus the
  colocated policy reminder, `src/RULES.md`). No new `.rs` file may
  be placed directly at `src/` root — every module lives inside its
  subsystem directory as `dir/mod.rs`.
- Why: navigability (a contributor opening `src/` sees one entry
  point plus grouped subsystems, not a flat pile of files) and
  uniform module wiring (`mod.rs` owns declarations and re-exports).
  The cosmostrix Single-File Policy convention, codified here after
  `src/term_reset.rs` drifted to the root (moved to
  `src/term_reset/mod.rs` — a file move, the module tree and every
  `crate::term_reset` path unchanged). Convention alone did not
  hold; the policy is now enforced.
- `src/main.rs` stays bootstrap/wiring only — parse, dispatch, exit
  (soft LOC target in the size section below).

### Enforcement

`scripts/gates/check-loc.sh` checks the root layout FIRST (a stray
root module fails before any line is counted), then walks the LOC
cap — one walk, two invariants, riding everywhere the size gate
already does (`scripts/gate-keepers.sh` section 9, the CI
gatekeepers job).

## File Size

### Rust sources (hard cap 600, no mercy)

- Rust source files must stay under `600` lines (hard cap, owner rule —
  NIGHT-improve-44, the no-mercy era).
- The scope is EVERY tracked `.rs` file ANYWHERE in the tree: the
  checker autodetects the file type and walks the whole git index —
  `src/**`, `test/**`, `ebpf/src/**`, `build.rs` + `build/*.rs`, and
  any future `.rs` home is covered the day it lands (the 500-era
  scoped `src/` + `test/` + `build.rs` by hand; the 600-era scope is
  the tree). Untracked-but-present files are checked too, so a new
  over-cap file fails before the commit.
- It excludes `*.md`, `*.txt`, generated files, lockfiles, assets, release
  artifacts, `.git/`, and `target/` (gitignored already).
- `src/main.rs` has a soft target of `100-300` LOC in a mature project and
  should remain bootstrap/wiring only.
- NO exemptions: the `// LOC_EXEMPT:` marker the 500-era honored as
  tracked debt is RETIRED for Rust. A file over the cap is split into
  modules the same hour — a pure move, precision kept, gates green in
  between (the eight over-cap files of the 500-era all split under
  improve-44's own task series: the CLI declaration, the dispatch
  helpers, build.rs by its own retired improve-31 plan, and the five
  eBPF cores).

### Enforcement

`scripts/gates/check-loc.sh` (wired into `scripts/gate-keepers.sh`) walks
every tracked `.rs` file by type, prints every file's count, and fails on
any file over the cap. There is no exemption path: the marker is gone.

### Scripts (hard cap 1000, NIGHT-lts-2)

- Every `.sh` and `.py` file under `scripts/` (recursive) must stay
  under `1000` lines (hard cap, owner rule). The budget is wider
  than Rust's on purpose: a one-shot harness legitimately bundles
  its constants, its stage table, and its verdict plumbing in one
  self-contained file — but no script grows unbounded.
- The NIGHT-improve-44 policy names the remedy: a script over the
  cap SHOULD SPLIT INTO MODULES (a package import graph, one stage
  family per module). The split is the fix; the marker below is
  only the honest IOU while the split waits.
- The exemption mechanism is the marker twin of the Rust contract
  (hash syntax — the sh/py comment convention):

  ```bash
  # LOC_EXEMPT: <one-line justification>
  ```

  Same discipline: tracked migration debt, no hardcoded allowlist,
  the exemption lives with the file it exempts.
- The three flagship harnesses (supermassive v1 at 2858, v2 at 1361,
  proof-claims at 1159) carried their markers BEFORE the checker
  existed; the gate is what turned those declarations from prose
  into a live, every-push audit. A marker is an honest IOU, not a
  license: retiring one means an actual split (module package) or
  an actual shrink, and the split of any flagship is its own NIGHT
  task with its own micro-commit cycle, never a drive-by.

### Enforcement

`scripts/gates/check-scripts-loc.sh` (wired into `scripts/gate-keepers.sh`
section 16) scans every `.sh`/`.py` under `scripts/`, prints each
file's count, and fails on any file over the cap without an exemption
marker.

## CI Runtime Caps

Every workflow job declares `timeout-minutes` — an uncapped job is a
lane that hangs to the platform's default (hours) instead of failing
loudly. The cap is a maximum, and the estate's sanctioned floor for
that maximum is 10 minutes: below it, a cap kills honest work on
runner jitter rather than on real failures.

The estate ceiling is 15 minutes (the owner's night-fly-1 law,
2026-11-22): no CI job runs past it. A lane that cannot deliver its
verdict inside 15 minutes is micro-split — the split lever is real
engineering (per-harness matrix jobs, phase jobs, per-target legs),
never a bigger cap. The law's motivation is measured, not
hypothetical: the nightly kani solver-bound tier burned its full
300-minute cap on its single scheduled fire (run 44896512098,
2026-11-21) and died CANCELLED with zero solver verdicts — 300.6
minutes of runner for no finding is exactly the fatal shape the
ceiling outlaws. That tier retired; its record lives in
proofs.yml's header and the night-fly-1 audit.

The exception the law names for itself: publish- and
maintenance-critical lanes — release.yml, reproducible.yml,
maintenance.yml, crates-io.yml, and (since night-cyber-blade-6)
pr-ship.yml, the task ship lane whose wait loop must outlive the
battery it waits for — keep their larger caps (and, where they had
one, their clock), because a release build, a dependency sweep, or
a merge-wait is not a per-push test. The same exception carries
(since night-independent-8) pr-expiry.yml, the task pull request
expiry sweep — the review queue's own age is state no commit event
carries, so the lane rides an hourly clock at the 10-minute floor.

No test lane rides a schedule (the same law): every test is
trigger-by-commit on main. The NIGHT-improve-9 one-clock design
(daily/weekly cron slots for scanners, fuzz, miri, the verify lane)
is retired; only the exception workflows above may keep a
`schedule:` trigger (pr-expiry.yml rides the exception the same way
maintenance.yml does — the queue it watches decays without commits).
The deep fuzz session rides the dispatch
button's `deep` input instead of a clock.

`scripts/gates/check-timeout-caps.py` (wired into
`scripts/gate-keepers.sh`) is the enforcement — three laws, one
gate: every job in `.github/workflows/*.yml` must declare a cap, the
cap must sit in [floor, ceiling] outside the exempt set, and a
`schedule:` trigger may appear only in the exempt set. A missing,
too-tight, over-ceiling, or scheduled test lane fails the push with
the file:job list. The measured basis for every cap rides the
night-fly-1 audit record.

## Rust Toolchain Pin

- `rust-toolchain.toml` pins a concrete `X.Y.Z` version — never a
  channel alias (`stable` drifts; a future release could silently
  break the build). This is the dormant-mode policy.
- The pin must agree with `Cargo.toml` `rust-version` (MSRV, major.minor)
  and every workflow `RUST_VERSION` env that installs a toolchain.
- The eBPF nightly family (NIGHT-lts-9) is the SECOND pin:
  `ebpf/rust-toolchain.toml`'s dated `nightly-YYYY-MM-DD` is the
  authority, and every duplicate site must agree — the workflows'
  `toolchain:` installs, `build.rs`'s `EBPF_TOOLCHAIN` const (what
  the nested build invokes), and
  `scripts/package/uninstall.sh`'s hint. A bare `nightly` alias is rejected
  for the same reason the stable gate rejects `stable`.
- Bump everything in one command: `./scripts/dev/rust-version-to.sh <X.Y.Z>`
  (idempotent, refuses dirty trees, audits docs for stale references,
  verifies sync as its final gate). The eBPF nightly family is bumped
  by hand — the sync gate is what makes a half-bump loud.
- `scripts/gates/check-rust-version-sync.sh` (wired into `gate-keepers.sh`)
  fails the gate on any disagreement or on a channel alias, in either
  pin family.

## Build Law — a warning is a failure

- Every build denies rustc warnings (night-cafe-3, the owner's law:
  any build that outputs a warning IS a failed build). The deny rides
  every route the graph compiles through: `.cargo/config.toml`'s
  `[build]` and both `[target.*]` musl blocks (target-level flags
  shadow build-level ones, so the law repeats per route), all four
  `pro-*` alias compositions, `ebpf/.cargo/config.toml` (the direct
  local eBPF build), and `scripts/build.sh`'s linker exports (a set
  RUSTFLAGS env shadows the config, so the linker-arg lane appends
  the deny last — last lint-spec wins in rustc, a caller's `-A
  warnings` cannot re-enable it).
- CI has led with `-D warnings` since the discipline landed: the
  workflow-level env, the clippy lanes (`-- -D warnings`), the alias
  compositions, and the release matrix. The local paths now match
  byte-for-byte: a warning fails a dev's `cargo build` exactly as it
  fails CI.
- clippy lints are the same law on their own lane: every clippy
  invocation carries `-- -D warnings` (build.sh and CI agree).
- A dependency crate that starts warning at a future toolchain bump
  fails the build loudly — that is the law working, not a regression:
  the estate either pins the crate or fixes forward, never builds
  on a warning.

## Documentation Disclaimer

- Every living `.md` file carries the stale-data disclaimer at the
  bottom (`<!-- ZELYNIC-DISCLAIMER -->` block).
- `CHANGELOG.md` is excluded — a frozen historical record, never
  rewritten (the same exclusion policy as every other gate). The
  former CHANGELOG-V11-ERA.md root duplicate was removed in
  NIGHT-dinner-19; its frozen content lives in git history.
  `CHANGELOG-V20-ERA.md` (NIGHT-improve-43, the v20-era split of
  the live file at the b743d9c blob) was moved out of the root by
  the same task's re-issue into
  docs/archive/CHANGELOG-V20-ERA.md — the frozen-history home
  whose path prefix this gate already exempts; the record itself is
  never rewritten, and it carries the archive wrapper the PRE_V11
  file established (license header, archive note, bottom
  disclaimer), so nothing is demanded of it here either.
- Inject with `./scripts/gates/inject-disclaimer.sh`; verify with
  `./scripts/gates/inject-disclaimer.sh --check` (wired into
  `gate-keepers.sh`; the gatekeeper's `--fix` auto-injects).

Rationale: maintainers (and AI agents) update source code but forget to
sync every doc that references a number, path, or symbol. Chasing
perfect sync has diminishing returns; the uniform disclaimer asks
readers to cross-check the source instead.

## Tell Once (no duplication)

Every fact, rule, procedure, and topic lives in exactly ONE document —
its home. Other documents link to the home; they never restate the
content. The law's precedents: NIGHT-docs-7 deduplicated the README's
usage sections into docs/USAGE.md ("each topic one home"), and the
README's trademark section says "the contact channels live there, told
once" rather than repeating TRADEMARK.md's contact list.

- A section that restates another doc's content is a future drift
  point: one copy gets updated, the twin goes stale, and the reader
  cannot tell which is true. The disclaimer (above) covers honest
  decay; duplication manufactures it.
- A summary is not duplication when it links to the home and adds no
  second copy of the details (a one-line pointer with a "why", not a
  paraphrased table).
- Historical records are exempt: CHANGELOG entries and
  docs/archive/ files record what their day said — history is not a
  stale reference (the same carve-out the disclaimer gate applies).
- Enforcement is review discipline, not a script: docs changes are
  audited for duplication at PR time, and the maintenance series'
  depth audits re-check the living docs. When a duplicate is found,
  the newer copy loses; the home wins.

## Language Discipline

- The repository is English-only: comments, docs, script text, and
  string literals. Chat may be mixed-language; committed artifacts
  never are.
- Non-Latin scripts (CJK, Cyrillic, Arabic, ...) appear ONLY as
  intentional Unicode coverage data, and the carrying file
  self-declares with a marker comment (the same discipline as
  `LOC_EXEMPT` — no hardcoded allowlist, the exemption lives with
  the file, removing it means deleting the comment):

  ```rust
  // NON_LATIN_FIXTURE: <one-line justification>
  ```

- Indonesian vocabulary has no exemption path: fixtures are
  CJK/Cyrillic, never Indonesian prose.
- Frozen historical records (both CHANGELOG files, git history) are
  never rewritten — a non-English quote inside them stays as history
  (the NIGHT-improve-1 commit body quoting the owner's directive
  verbatim is the known example).

### Enforcement

`scripts/gates/check-language.sh` (wired into `scripts/gate-keepers.sh`
section 14; the CI `gatekeepers` job runs the whole script wholesale
with the full tool set) scans every
text file for non-Latin scripts outside marker-declared fixtures and
for a curated, case-sensitive Indonesian word list. The emoji sweep
(gate-keepers section 8) is the sibling gate for emoji codepoints.

## Project Name Casing

- The project name is lowercase `zelynic` in every context — prose,
  titles, headings, code, CLI output, comments, commit subjects, and
  file paths — the nginx/curl convention (BRANDING 3.1, codified in
  NIGHT-dinner-21). No context capitalizes it, including the start
  of a sentence.
- The one uppercase family that survives is identifiers, never the
  name itself: the `ZELYNIC_*` environment variables, the
  `<!-- ZELYNIC-DISCLAIMER -->` marker, and the all-caps banner
  comment titles heading the `scripts/` gate files.
- Nothing is excluded from the scan: every tracked file and every
  tracked path is checked, hidden trees (`.github/`, `.cargo/`)
  included.

### Enforcement

`scripts/gates/check-name-case.py` (wired into
`scripts/gate-keepers.sh` section 19) classifies every name token
case by case and fails the build on any casing outside the two
legal families above — a capitalized first letter, internal
capitals, or all-caps prose all fail with file:line:token.

## Manual Workflow

Use a test-first loop:

1. Run the relevant test/check.
2. Review the output.
3. Fix the issue or continue only after understanding the result.

Do not guess past failing checks.

## Release Honesty

- The validated limiter path is `zelynic strict` (either lane —
  one target, or a `::` list sharing one bucket; NIGHT-improve-53).
- The `zelynic block` family shares the same pinned-map enforcement
  mechanism (zero-rate policy).
- Do not overclaim enforcement beyond what the pinned maps + watchdog
  actually guarantee.

## Test Discipline

Tests must verify **behavior**, never **identity**. A test assertion that
a constant value matches itself (tautology) provides zero information and
breaks the suite on every unrelated change.

### Forbidden: tautological version assertions

```rust
// FORBIDDEN — Cargo.toml always contains its own version field.
// Always true, zero information.
assert!(include_str!("../Cargo.toml").contains("version = \"3.1.1\""));
```

### Forbidden: test-on-test meta-pattern

Tests must not assert that **other test files** contain a particular
literal string. Every version bump would force manual edits across
multiple test files just to satisfy one meta-test.

```rust
// FORBIDDEN — tests that another test file contains a literal version.
let p14 = include_str!("ledger_p14_tests.rs");
assert!(p14.contains("1.2.3"), "p14 tests must assert 1.2.3");
```

### Allowed: dynamic version assertions

```rust
// ALLOWED — env!() injects the compile-time package version from
// Cargo.toml [package] version. Single source of truth.
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
assert!(include_str!("../Cargo.toml")
    .contains(&format!("version = \"{}\"", CURRENT_VERSION)));
```

### Allowed: historical CHANGELOG assertions

Asserting that a past release has an entry in CHANGELOG is legitimate —
those entries are immutable historical record and remain valid forever.

```rust
// ALLOWED — verifies CHANGELOG has an entry for a historical release.
let changelog = include_str!("../CHANGELOG.md");
assert!(changelog.contains("## v3.0.1"));
```

### Enforcement

`scripts/gates/check-version-anti-patterns.sh` (run by `build.sh check-all`)
scans `src/**/*.rs` for forbidden patterns and fails the build if any
are detected. The guard catches:

- `contains("version = \"X.Y.Z\"")` and `contains(r#"version = "X.Y.Z""#)`
- Test-on-test meta-pattern: `include_str!()` another test file followed
  by `contains("X.Y.Z")` semver literal

If a future test genuinely needs the current package version, use
`env!("CARGO_PKG_VERSION")` — never hardcode the literal string. The
current package version is already verified by
`test/integration/smoke.rs::test_version` (which uses the `--version` CLI
option), so per-module version assertions are redundant anyway.

<!-- ZELYNIC-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`, `ebpf/src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (target count, LOC, rate bound),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
