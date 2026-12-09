<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Contributing to zelynic

Thank you for your interest in contributing to zelynic! This document covers
the build process, project structure, and coding standards.

## Code of Conduct

Participation in every project space (issues, pull requests, discussions)
rides on the [Code of Conduct](CODE_OF_CONDUCT.md) — the estate runs on
precision and honest discussion, and the short version of its standards is
"boring and serious": report anything abusive to
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me).

## Contributor License Agreement

zelynic is dual-licensed (AGPL-3.0-only + Commercial), so contributions
ride on the [Contributor License Agreement](CLA.md): it grants the
Owner the right to relicense your Contribution — including into the
commercial lane — while you keep full copyright of your own work.
There is no separate document to sign: the DCO-style `Signed-off-by:`
line is the acceptance. Sign every commit with `git commit -s` (the
flag appends the line from your configured git identity), or comment
`I have read the CLA and I agree` on the pull request. The full terms
and the acceptance options live in [CLA.md](CLA.md).

## Prerequisites

- Rust 1.98+ (pinned to a concrete version in `rust-toolchain.toml`)
- The eBPF nightly pin + bpf-linker 0.11.1 — one-time, one command:
  `./scripts/dev/bootstrap-ebpf.sh` (idempotent, and it self-repairs a
  damaged toolchain install; `--check` reports status only)
- A kernel that can run zelynic — the requirement line and the full
  compatibility matrix live once in
  [docs/KERNEL_COMPATIBILITY.md](docs/KERNEL_COMPATIBILITY.md)

## Build

The build commands (plain release, the pro-native host aliases, and
the arch-baseline release aliases) live once in the README —
[Install from source](README.md#install-from-source),
[Native-CPU host builds](README.md#native-cpu-host-builds), and
[Arch-baseline release builds](README.md#arch-baseline-release-builds-v3--v4) —
the same commands apply for contributors. One contributor-specific
note: the alias-injected `-C target-cpu=` flag (native or x86-64-v3/v4)
tunes the HOST binary only (build.rs strips it from the nested eBPF
build, NIGHT-hunt-28), so bpfel objects stay identical no matter
which alias built them.

Since NIGHT-ask-2 the `ebpf` feature is the DEFAULT (a plain
`cargo install zelynic` must land the full build), so a plain
`cargo build` / `cargo test` in a git checkout needs the eBPF
toolchain from Prerequisites above. The dormant quick lane — the
stable-toolchain binary with the eBPF surfaces disabled — is the
explicit opt-out: `cargo build --no-default-features` (that is also
the lane `./scripts/build.sh check-all` tests locally; the
feature-on test lane runs in CI). A tree that HAS the ebpf/ sources
always builds them from source: the ebpf-prebuilt/ objects stage
only for registry tarballs, never as a silent local substitute.

## Project Structure

```
src/
  main.rs              — entry point (the only Rust file at src/ root)
  cli/
    mod.rs             — CLI definition (clap) + brand clap styles
    surface.rs         — the Commands enum: every subcommand, alias, and flag
    root.rs            — the Cli struct: globals, version banner, help
                          interception (the 600-line cap split, NIGHT-improve-44)
    ux.rs              — CLI UX contract: clap error bridge, help footer,
                          exit codes, rate/duration typo tips
    argv.rs            — argv forensics: re-derives parser state the error lost
    redirects.rs       — the retired-verb redirect tables (observe/top, the
                          masterclass + sweep retirees, help)
    rescue.rs          — the flag-rescue family (split from ux.rs, NIGHT-improve-42)
    scope.rs           — the --print-json scope contract
    styles.rs          — clap brand styling (cosmostrix contract, NIGHT-hunt-5)
    suggestion.rs      — suggestion engine (edit distance + case-insensitive
                          Jaro for flag rescue)
    tips.rs            — value-suggestion tips (the rate/duration typo rescue)
    json_error.rs      — the JSON error contract (one shape for every error)
  commands/
    mod.rs             — dispatchers + shared root/ebpf guards
    target_grammar.rs  — the masterclass target grammar (the '::' list /
                          URI lane router, NIGHT-improve-53)
    strict.rs          — strict handlers (the single + group lanes)
    strict_all.rs      — the strict --all sweep lane (night-during's LOC-cap split)
    block.rs           — block handlers (single, group, and the --all sweep lane)
    cleanup.rs         — unstrict handlers (single, group, and the --all reset)
    guarantee.rs       — the --floor/--ceil bracket family (improve-40, schema v24)
    rates.rs           — CLI rate-string resolution
    safety.rs          — dangerous-target blocklist + guards
    safety_id.rs       — the cgroup-ID door of the dangerous-target guard
    monitor.rs         — status + eagle-eyes live-monitor handlers
    list_apps.rs       — the list-apps discovery handler
    eagle.rs           — the eagle-eyes --depth handler (NIGHT-master-1)
    eagle_focus.rs     — the --depth traffic focus window
    probe.rs           — the self-proving enforcement probe (charger-core-1-b)
    probe_report.rs    — the probe's verdict family + output surface
    probe_role.rs      — the probe's child roles (the server/client pair)
    recover.rs         — the crash-recovery handler (`zelynic recover`)
    sig_report.rs      — the `sig` command's six-depth signature report
    sig_commit_sig.rs  — the D5 commit-signature policy (night-solid-defense-2)
    help.rs            — --help reference (single authority; the man
                          renderer was removed in NIGHT-hunt-12)
    help_flags.rs      — the --help reference's flag estate (NIGHT-hunt-39)
    dispatch_common.rs — dispatch-shared surfaces (the apply-verb epilogue,
                          NIGHT-improve-28; the 600-line cap split)
  ebpf/
    mod.rs             — module exports (the observer + limiter engine)
    bpf_syscall.rs     — raw BPF syscall helpers (create + pin bpf_links)
    bypass.rs          — the bypass-shadow audit core (the eyes)
    connections.rs     — per-cgroup process + connection detail (NIGHT-hunt-8)
      connections/     — the socket-table parsers (parse.rs), the per-PID
                         pidfd state machine (pidfd.rs), the type
                         contract (types.rs)
    display.rs         — status display: human table + JSON output
      display_json.rs  — the status JSON assembly (charger-core-3b split)
      display_json_recwn.rs / display_json_ring.rs — the RECWN and
                         rate-ring JSON families
      display_lines.rs / display_order.rs / display_recwn.rs — the
                         table renderers, the name-first row-order law,
                         the RECWN line
    embedded.rs        — aligned, build-validated embedding of both BPF
                         objects (NIGHT-hunt-29/30)
    helper_ladder.rs   — the per-helper capability ladder (night-frontier-Z5)
    host_caps.rs       — the Adaptive Orchestra: one capability probe
                         (night-netrunner-2)
    kernel_floor.rs    — the kernel release floor (night-netrunner-1, the
                         5.15 attach refusal)
    loader.rs          — eBPF loader: load, attach, read cgroup counters
      loader/delta.rs  — the observer's counter-delta family
    lock.rs            — file-based lock against concurrent operations
    pin.rs             — pin path constants + cleanup helpers
    render.rs          — responsive render engine for eagle-eyes (NIGHT-hunt-7)
      render/          — the eagle / detail / focus frame renderer estate
    trace.rs           — verbose trace line formatters (the -v contract)
    identity/
      mod.rs           — identity mapping: cgroup IDs to names and users
      name_walk.rs     — the one-walk name-set resolver (NIGHT-hunt-28)
      pathwalk.rs      — the cgroup id-to-path resolver
      tally.rs         — per-cgroup comm tally + majority-vote representative
      drift.rs         — the identity drift alarm (the netns/iface STALE
                         verdict, night-frontier-Z3)
      depth.rs / depth_walk.rs — the per-pid deep facts for eagle-eyes
                         --depth (NIGHT-master-1)
      container/       — the docker:// k8s:// netns:// iface:// resolvers
    limiter/
      mod.rs           — Limiter struct + lifecycle (attach / open_pinned) + re-exports
      types.rs         — constants + BPF map structs + high-level API types
      schema.rs        — the BPF schema-version anchor + history (the
                         NIGHT-private-research-2 split; re-exported
                         through types.rs)
      schema_ledger.rs — the schema-version ledger (the versioned record)
      format.rs        — burst-size computation + rate formatting helpers
      parse.rs         — the value parsers (NIGHT-private-research-3 split)
      policy.rs        — policy operations + the sweep admission rule
                         (NIGHT-hunt-27)
      policy_write.rs / policy_lines.rs — the write surface + its
                         verbose traces (NIGHT-hunt-9)
      stats.rs         — status printing + map readers + identity accessors
      reclaim.rs       — bucket/stats slot reclamation on unstrict/recover
                         (the LTS budget, NIGHT-improve-10)
      lanes.rs         — the u32-keyed map acquisition lanes
                         (the error-path audit, NIGHT-hunt-20)
      mmspa.rs         — the MMSPA generation word + the leaf-cache flush
                         every policy mutation runs (NIGHT-private-research-2)
      atomic.rs        — the policy-mutation ledger (one mutation this invocation)
      rate_ring.rs     — the one-second rate-ring windows
      resolve.rs       — one name's matched (pid, cgroup) pairs
      zombie.rs        — the zombie-root lens verdict (the ring's reading)
      during.rs / during_map.rs / during_parse.rs — the self-expiring
                         rows: the clock bridge, the monotonic span
                         translation, the duration grammar (night-during,
                         schema v23)
      pace.rs          — the pacing sock_ops loader (the EDT lane, schema v27)
      hist.rs          — the histogram bucket pin (HIST_BUCKETS, schema v35)
      unstrict.rs      — the removal's announce voice (night-dragon-fly-6)
    lock.rs            — file lock (concurrency guard)
    pin.rs             — BPF pin cleanup
  capabilities/mod.rs  — eBPF support check (doctor)
  output/
    mod.rs             — capability-aware brand styling layer + broken-pipe-safe
                          print macros + suggestion white semantic
    labeled.rs        — line-aware labeled error/warning renderer
  info/mod.rs          — version report (-V)
  update/mod.rs        — --check-update
  terminal/
    mod.rs           — alt-screen box mode + the monitor loop
    diff.rs          — diff-based render engine (NIGHT-improve-2, the
                        cosmic dragon render engine adaptation: shadow,
                        dirty runs, single write syscall, idle zero-emit;
                        NIGHT-improve-6: top-aligned scroll-free tall
                        regime); unit pins in test/terminal/diff_tests.rs

ebpf/                   — the pure-Rust BPF source (aya-ebpf; NIGHT-improve-1
                          phase 3): nightly-only crate, built by build.rs's
                          nested cross-build and embedded into the binary
  ebpf/src/main.rs      — the observer programs (egress + ingress traffic
                          counters, throttle, events)
  ebpf/src/math.rs      — the enforcement arithmetic (refill, fill-detect,
                          fractional carry, clamps): pure core, #[path]-
                          shared with the userspace test tree (depthbore-1)
  ebpf/src/bin/limiter.rs — the token-bucket enforcer (enforce_dl ingress +
                          enforce_ul egress, eleven PIN_BY_NAME maps)

scripts/
  build.sh             — check-all orchestration
  gate-keepers.sh      — the wholesale non-code gates (the numbered
                sections the script header owns; the shell quad's
                four sub-checks count separately — run
                before every commit; the first run self-installs
                .githooks/pre-commit — the commit-time gate,
                NIGHT-dinner-1: prebuilt lane parity, plus the
                advisory actions-pin health arm, NIGHT-improve-40)
  package/            — the install family (NIGHT-dinner-27 moved
                the repo-root pair here, the clutter retired; the
                install half itself retired with
                scripts/package/install.sh in
                night-dragon-maintenance-3 — the from-source path
                is bootstrap-ebpf.sh + a plain cp)
    install-on-my-machine.sh — user-space build, escalated install
    uninstall.sh     — the install's exact inverse
  setup.sh             — the lazy one-command pipeline (NIGHT-improve-18:
                bootstrap + static pro-native-musl flagship build,
                rootless self-test, the sudo supermassive matrix, then
                a next-steps menu; every phase idempotent)

  bench/               — measurement harnesses
    benchmarking.sh    — CPU/memory overhead measurement (wraps
                benchmarking.py)
    frame-bench.py     — the 10s A/B frame benchmark (density gini,
                frame entropy, fps, dirty cells, emitted bytes; the
                protocol in the script header)
    proof-claims.sh    — honesty harness (NIGHT-boost-8; wraps
                proof-claims.py: proves the four README headline
                claims live — no daemon, pure eBPF, per-app
                per-cgroup, precision 0.00% with its honest live
                residual; --self-test engine smoke for CI)

  ci/                  — workflow-support scripts
    supermassive-init.sh — the CI supermassive VM bring-up
    actions-version-sweep.sh — the actions-pin sweep engine
                        (NIGHT-improve-39: reads every uses: pin
                        against upstream; --dry-run reports, --apply
                        heals; the commit-time health gate runs it
                        read-only, and since night-cafe-2 the gate's
                        --apply seat wraps this apply with preflight
                        honesty and a fail-closed backup)

  depth/               — per-surface depth harnesses (root unless noted)
    crash-recovery-test.sh — `recover` on stale pins + crash cycles
                        (NIGHT-cleanup-2: kept — the recover-on-stale
                        contract has no other e2e coverage)
    endurance-test.sh  — the churn-amplified endurance battery (wraps
                endurance-test.py; NIGHT-blade-6)
    install-flow-test.sh — install/uninstall end-to-end flow
    limiter-depth-test.sh — flagship limiter depth stress test
                (NIGHT-master-1; wraps limiter-depth-test.py:
                self-contained loopback traffic, dedicated test
                cgroup, measured rate accuracy + kernel-drop proof +
                BPF accounting cross-check + drift guard + reload
                cycles; the tool for validating a new distro)
    nonroot-depth-test.sh — unprivileged contract matrix
                (NIGHT-hunt-13; rootless by design)
    race-condition-test.sh — cross-process lock contract under
                concurrent CLI invocations (NIGHT-cleanup-2: kept —
                Rust unit tests cover lock logic only)
    reload-test.sh     — rate change during ACTIVE traffic (the
                no-gap combo supermassive's separate reload and
                sustain stages do not produce)

  dev/                 — developer tooling
    bootstrap-ebpf.sh  — rootless eBPF toolchain bootstrap
    install-bpf-linker.sh — the pinned static bpf-linker installer
    rust-version-to.sh — one-command Rust toolchain bumper
    version-to.sh      — one-command crate-family version bumper
                (the family is detected from the root [package] name
                — manifests + locks, tracked or uncommitted;
                night-cafe-mclaren-1)

  gates/               — the gate-keepers sections, one file each
    check-headers.sh   — license header check (rs/c/h/py/sh/toml/yml/md)
    check-language.sh  — English-only language gate (non-Latin scripts +
                        Indonesian vocabulary detector; NIGHT-hunt-19)
    check-loc.sh       — Rust file LOC cap (500, // LOC_EXEMPT:
                        markers) + the src/ root single-file policy
                        (NIGHT-blade-15)
    check-permissions.sh — 644/755 permission guard
    check-policy.py    — copyright + SPDX policy check
    check-release-parity.sh — release -C codegen token parity: the four
                        pro-linux-amd64-* aliases in .cargo/config.toml
                        match the release workflow matrix rustflags
                        (NIGHT-lts-9 — a local release-shape build IS
                        the release shape)
    check-rust-version-sync.sh — toolchain pin == MSRV == CI pin, plus
                        the eBPF nightly pin family
                        (ebpf/rust-toolchain.toml == workflow installs
                        == build.rs == install/uninstall; NIGHT-lts-9)
    check-scripts-loc.sh — scripts LOC cap (1000, # LOC_EXEMPT: markers)
    check-version-anti-patterns.sh — no hardcoded version strings
    check-version-family-sync.sh — crate-family version parity: every
                        detected family manifest and lock [[package]]
                        entry carries the root version, wherever it
                        lives (night-cafe-mclaren-1)
    inject-disclaimer.sh — .md stale-data disclaimer (inject + --check)
    check-actions-pins.sh — the commit-time actions-pin health gate
                        (NIGHT-improve-40: the sweep engine read-only
                        at commit time, advisory by default, strict an
                        opt-in; night-cafe-2 adds the on-demand --apply
                        heal seat — the sweep's apply under the gate's
                        preflight honesty and a fail-closed backup)
    check-commit-gate.sh — the pre-commit engine the hook shim runs
                        (sections 1-2 fail closed on the prebuilt
                        lane; section 3 is the advisory pin arm)
    check-name-case.py — the lowercase name-case rule
                        (NIGHT-dinner-22)
    check-prebuilt-parity.sh — the ebpf-prebuilt/ lane parity gate
                        (NIGHT-ask-2: manifest rows plus the live
                        ebpf/ tree-hash pin)

  lib/                 — shared harness libraries
    harness_lib.sh     — shared colored-harness helpers (log_* /
                        check_* / counters; sourced by the three
                        colored root-run harnesses, NIGHT-hunt-21 —
                        the bash twin of zelynic_harness_lib.py)
    zelynic_harness_lib.py — the python harness twin (BAND_LO/HI,
                        fleet/verdict plumbing, NIGHT-improve-11)

  release/             — release-support machinery (the release
                        PAGE itself is GitHub's default now:
                        generate_release_notes on
                        .github/workflows/release.yml's publish
                        step — night-simple-1 retired the custom
                        body generator and its classifier battery)
    refresh-prebuilt.sh — regenerates ebpf-prebuilt/ after any
                        ebpf/ change (the parity lane's own ritual;
                        the wholesale gate fails until this runs)
    wait-for-ci.sh     — the publish/release serialization gate
                        (waits for a workflow run's conclusion on a
                        SHA; WAIT_WORKFLOW_PATH overrides the lane)

  sandbox/             — the local KVM micro-VM (NIGHT-think-1)
    zelynic-sandbox.sh — entrypoint
    rootfs-pack.py     — rootfs provisioner
    sandbox-init.sh    — the VM's PID 1
    smoke-cli.sh       — one-click rootless CLI smoke

  supermassive/        — the depth-battery family (v1..v4 plus the
                        MMSPA A/B lane; NIGHT-hunt-Z8: the listing
                        caught up with the family it describes)
    supermassive-test.sh — one-click supermassive test (NIGHT-master-2,
                renamed from brutal-stress-test in NIGHT-improve-11;
                wraps supermassive-test.py: one root mode, the 5+ min
                matrix (light retired in NIGHT-improve-19;
                --self-test is rootless) sweeping the whole command
                surface — strict/block/unstrict x single/multi/all,
                curl burst download + upload, rate ladder 1kb..1tb
                adaptive to hardware, five dedicated target cgroups
                plus a never-policed hq cgroup for the harness itself
                (one policed hook per stream, NIGHT-improve-12))
    supermassive-test-v2.sh — the survival battery (NIGHT-refactor-2:
                the guards, the kills, the regression re-proof, the
                crash teardown; --self-test rootless)
    supermassive-test-v3.sh — the container depth battery
                (NIGHT-improve-34: docker:// and k8s:// resolution
                end to end; wraps supermassive-test-v3.py; the full
                battery lives in the supermassive-container.yml E2E
                legs, the self-test in ci.yml)
    supermassive-test-v4.sh — the CLI depth battery
                (NIGHT-improve-35: every command, alias, option, color
                mode, typo, rate-explode shape, removed command, and
                hidden subcommand; wraps supermassive-test-v4.py; the
                full battery runs rootless in ci.yml's ebpf-host
                job, the self-test in the check job)
    mmspa-vs-legacy-test.sh — the MMSPA A/B lane (wraps
                mmspa-vs-legacy-test.py; --self-test rootless)
```

## Coding Standards

1. **LOC limit**: < 500 lines per `.rs` file (enforced by `scripts/gates/check-loc.sh`, wired into `gate-keepers.sh`; a file that cannot be split self-declares `// LOC_EXEMPT: <reason>`)
2. **Copyright + SPDX**: every source, config, and doc file must have:

   ```
   SPDX-License-Identifier: AGPL-3.0-only
   ```

   (comments prefixed per language; `.md` uses HTML comments. Enforced by
   `scripts/gates/check-headers.sh`.)
3. **License**: AGPL-3.0-only
4. **Rust toolchain**: pinned to a concrete X.Y.Z in `rust-toolchain.toml`
   (never `stable` — dormant-mode policy). Bump with
   `./scripts/dev/rust-version-to.sh <X.Y.Z>`; sync enforced by
   `scripts/gates/check-rust-version-sync.sh`.
5. **No tc/nft/systemd-wrapper**: pure eBPF only on `main`
6. **Fail-safe**: BPF programs return 1 (allow) on every error path
7. **Lowercase units**: rate formats use `kb`, `mb`, `gb` (no uppercase, no `/s`)
8. **Dependency discipline** (NIGHT-hunt-6 supply-chain rule): every
   direct dependency needs live call sites and an entry in
   `docs/DEPENDENCY_AUDIT.md`; feature lists are trimmed to the modules
   actually used (`default-features = false` + explicit features, see
   the `clap`/`nix` entries in `Cargo.toml`); zero-call-site deps get
   removed, not kept "for later". No time crates — wall-clock math is
   the Hinnant civil-from-days algorithm in `build.rs` (chrono is
   banned in `deny.toml`; re-adding it fails CI). `deny.toml` runs the
   full feature graph (`all-features = true`), so the eBPF subtree is
   inside every advisories/licenses/bans check.
9. **English-only language**: comments, docs, script text, and string
   literals are pure English (chat may be mixed-language; committed
   artifacts never are). Non-Latin scripts appear only as
   marker-declared Unicode fixtures (`// NON_LATIN_FIXTURE:`).
   Enforced by `scripts/gates/check-language.sh` (gate-keepers section 14;
   the CI `gatekeepers` job runs the whole script wholesale).

## Pre-commit

```bash
./scripts/build.sh check-all
./scripts/gate-keepers.sh
```

`build.sh check-all` runs the Rust-side gates: toolchain check, cargo fmt
--check, cargo clippy --all-targets --all-features -D warnings, cargo test,
cargo audit + cargo deny (both skip with a warning when not installed),
the repository policy check (check-policy.py), and the version-string
anti-pattern check. The `-q` / `--quiet` option cuts the output down to
the essentials — per-check OK lines, warnings, failures, no banners — and is
the exact shape the CI "build.sh check-all -q" job runs (NIGHT-boost-7;
renamed from "Lint & Test" in NIGHT-boost-11): the gate
CI enforces and the gate the owner runs before a commit are one
invocation, so the two can never drift apart. One environment note for
shallow clones (`--depth=1`): cargo-deny reads `.git/FETCH_HEAD` for the
commit timestamp, and the clone only writes it on its first fetch —
run `git fetch` once before the first deny check. `check-all` now names
that fix up front instead of letting the cryptic
"failed to get 'FETCH_HEAD' metadata" error surface (the
night-verdict-closure-T8 find).

Tests are hermetic by contract (the night-peak-lts closure review's
CLAR-2): every color/term environment variable a test depends on is
pinned by the test itself — `env -i HOME=$HOME PATH=$PATH cargo
test` must pass, and the CI's does. If a test fails under your
shell's `NO_COLOR`/`CLICOLOR*`/`TERM` but passes under `env -i`,
that is the test's bug, not your environment's — fix the pin, never
the shell.

`gate-keepers.sh` runs the numbered non-code gate sections (the script
header is the living inventory; the shell
quad's four sub-checks count separately in the
summary) — the shell quad (bash -n + shellcheck + shfmt + source resolution) on shell scripts, yamllint + actionlint
on workflows, TOML validation,
codespell, markdownlint (NIGHT-improve-38, the docs tidying gate), SPDX license headers (check-headers.sh), file permission guard
(644 files / 755 executables and directories), the repo-wide emoji sweep,
the 600-line Rust LOC cap (check-loc.sh), the toolchain-pin sync check
(check-rust-version-sync.sh — both pin families, the stable toolchain and
the eBPF nightly, NIGHT-lts-9), rustfmt on the ebpf/ crate (the exact
CI-parity command the Gate-keepers workflow runs — the former
clang-format gate retired with the C sources in NIGHT-improve-1
phase 3), the documentation disclaimer
check (inject-disclaimer.sh), the test-tree discipline (NIGHT-hunt-17:
every .rs test file under the single `test/` tree), the English-only
language gate (check-language.sh), the python lint + format gate
(ruff, NIGHT-improve-13 cosmostrix parity: ruff check with the explicit
.ruff.toml rule set + ruff format --check at the scripts/ house width,
line 100), the 1000-line scripts LOC cap (check-scripts-loc.sh,
NIGHT-lts-2), and the release -C parity gate
(check-release-parity.sh, NIGHT-lts-9: the local pro-linux-amd64-*
aliases match the release matrix's codegen tokens), and the prebuilt
eBPF parity gate (check-prebuilt-parity.sh, NIGHT-ask-2: the
ebpf-prebuilt/ objects match their manifest and pin the live ebpf/
tree hash, so any ebpf/ change fails the gates until
refresh-prebuilt.sh regenerates the lane). The script's first run on
a clone also self-installs .githooks/pre-commit (NIGHT-dinner-1:
git config core.hooksPath=.githooks, repo-local) — from then on
every commit executes scripts/gates/check-commit-gate.sh: the
fail-closed prebuilt lane (parity on the staged tree + the ebpf/
<-> ebpf-prebuilt/ pairing rule — an ebpf/ change cannot be
committed without its refreshed lane even when the wholesale gates
are forgotten) and the advisory CI actions-pin health arm
(NIGHT-improve-40: check-actions-pins.sh reads every `uses:` pin's
freshness against upstream at commit time, classifies what it finds
MAJOR/MINOR/PATCH, and prints the verdict — current costs one line
(zero in auto mode), behind prints the table with its heal
commands; the verdict is
cached in .git/zelynic/ keyed on the workflows' content, so a
fresh commit costs nothing. Advisory by default because pin
freshness is a remote fact — a laptop without network, quota, or
the tools skips with a note instead of pretending; strict is an
opt-in: git config zelynic.actionsHealthCheck strict blocks on a
known-stale verdict; auto re-verifies cold, heals via the sweep's
--apply, stages the healed pins, and asks for exactly one
re-commit (the re-commit reads current and is silent);
ZELYNIC_ACTIONS_HEALTH=off silences it, and
--no-verify skips every hook as git itself promises). Missing tools
are skipped with a warning locally; the
Gate-keepers workflow (.github/workflows/gate-keepers.yml, unfiltered —
every push, docs-only included) runs the entire script wholesale with
every tool installed, so each section — current and future — is
enforced on every push. The build workflows carry the complementary
contract (NIGHT-boost-9, cosmostrix filter lineage): ci.yml's
`paths:` filter covers the surfaces its jobs compile or execute —
the Rust trees, the cargo manifests, deny.toml, and the whole
`scripts/**` tree as ONE directory glob (never a list of hardcoded
filenames: every new script a CI step consumes is covered without a
filter edit, and a missed edit would mean a silently skipped run);
every other change (docs, lint configs) rides the Gate-keepers
workflow alone and skips the compilers it cannot affect.

The third contract is the Supermassive workflow
(.github/workflows/supermassive.yml, NIGHT-ultimate-3's re-issued
label consolidated in NIGHT-improve-31; see the retired e2e.yml /
e2e-kernel-floor.yml headers in git history for the two-workflow
era): where the other workflows prove the CI-shaped surfaces with
CI-shaped steps, supermassive.yml proves the OWNER-FACING path —
it runs `scripts/setup.sh` itself (rustup resolving the toolchain
pin, bootstrap installing the dated nightly + bpf-linker into
$HOME, then the static musl flagship build — the only libc shape,
night-dragon-maintenance-6) and then BOTH supermassive
batteries inside a KVM micro-VM, under two resource envelopes
DERIVED from the runner at boot time (NIGHT-improve-33, the owner's
"cpu core, ram, etc don't set fixed let dynamic"; the small
envelope is renamed low — NIGHT-blade-3) — low specs (a quarter of
the cores floored at 1 + an eighth of the RAM floored at 1024 MB,
booting the TRUE documented floor kernel: jammy's 5.15.0-ABI LTS
line, fetched live from the main archive (no frozen mirror)) and
best specs (every core +
three quarters of the RAM, booting the archive's LATEST kernel,
resolved dynamically at run time — the dists index, each Release's
Date+Codename, the two newest distinct codenames, and the newest
generic unsigned image across their main + -updates pockets wins
via sort -V) — so the kernel span (the 5.15.0 floor to latest head) and
the machine span are proven per push. The payload is the static
musl flagship on the frozen ubuntu:22.04 userland (NIGHT-blade-12
once crossed the envelopes with the payload's libc, {low, best} x
{gnu, musl}; night-dragon-maintenance-6 retired the gnu legs with
the gnu packaging — the era's same-distro 24.04-rootfs runs and
their full-battery verdicts stand in the history). Its `paths:` filter is the
binary-shaping surface plus the harness itself (src/, ebpf/, the
cargo manifests, the toolchain pins, the setup/bootstrap/linker
scripts, the supermassive tree, the shared lib, the CI init
scripts, and the workflow's own file); `workflow_dispatch` fires
all four legs on demand — the pre-release machine-qualification
run.

The fourth contract is the release pipeline itself
(.github/workflows/release.yml, hardened in NIGHT-lts-9): a tag
push builds the four arch-baseline packages under invariants the
workflow enforces by itself, fail-closed. The version contract
holds at TWO levels — Cargo.toml's package version must equal the
tag BEFORE any compile cost is spent (the pre-build check), and
the built artifact must name the tag's version in its own self
report AFTER the build (the v3 legs execute `-V` and grep the
`zelynic: vX.Y.Z` header; the AVX-512 v4 legs, which a runner may
be unable to execute, grep the embedded version literal in the
bytes). The toolchain contract covers BOTH pin families: the
stable toolchain via RUST_VERSION (checked by
check-rust-version-sync.sh) and the dated eBPF nightly across
every site it lives in — the workflow installs, build.rs's
EBPF_TOOLCHAIN const, scripts/dev/bootstrap-ebpf.sh,
scripts/package/uninstall.sh, and
ebpf/rust-toolchain.toml as the authority (a half-bumped pin means
CI installs one nightly while build.rs invokes another). The
signing contract confines the GPG passphrase to the two steps that
use it — it never enters GITHUB_ENV, so no later step (including
the third-party upload-artifact action) ever sees it; only the
public key id crosses steps. And the parity contract
(check-release-parity.sh, gate 17) keeps the local
`cargo pro-linux-amd64-*` aliases' -C codegen tokens equal to the
release matrix's rustflags, so the README's "a local build
reproduces the release artifact's optimization tier" is enforced,
not asserted.

## Branch Strategy

The branch table lives once in the
[README](README.md#branches) — `main`, pure eBPF v11.x, maintenance
mode (branch history and the retired `intergalaxion` note are in
[docs/COSMIC_DRAGON_ARCHITECTURE.md](docs/COSMIC_DRAGON_ARCHITECTURE.md)).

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
