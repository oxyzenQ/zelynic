<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# The night-depth-hardening-gems-1 / night-zen-lts-Z-3 / night-zen-lts-Z-4 audit

> Audit date: 2026-12-01. Scope: the three task families of the
> session — night-depth-hardening-gems-1 (verify the existing
> innovations work or are gimmicks, then depth-harden them for LTS),
> night-zen-lts-Z-3 (depth audit of all infrastructure), and
> night-zen-lts-Z-4 (depth audit of the sharpest skill, the per-packet
> enforcement datapath), judged against the LTS five: stability and
> crash, hygiene, optimization, security hardening, and hidden failure
> modes. Audited at 79cc1f4 (the deps-maintenance bot commit, CI
> pending at session start). Method: the perstage probe discipline —
> three parallel probe passes over the datapath, the userspace, and
> the infrastructure, every finding re-derived by hand at the cited
> site before it earned a verdict, every arithmetic claim recomputed
> mechanically. Four probe findings dissolved on contact with the
> source; the ones that held are the record below.

## 1. The find that held: the epoch ledger carry truncated at high rates

The epoch ledger (repair-3/4, v17) banks a starved leaf's unspent
allowance as a carry in one packed u64 — bits 0..31 carry, bits
32..63 epoch (`drr_epoch.rs`, the module header's layout contract).
`ledger_note` closed the credit-then-spend step with a bare
`(room - spent) as u32`. The room is capped at the stockpile cap,
which the guarantee law derives from the rate:
`guaranteed_stockpile(rate, ceil)` = `quantum(ceil or rate)` =
`rate / 10` (the DRR window's share, `drr.rs`'s quantum). The
userspace write ladder admits `rate <= MAX_RATE = 1e12` (1 TB/s,
`src/ebpf/limiter/types.rs`), so a LEGITIMATE policy row carries a
stockpile cap of 1e11 — 23x past the carry field's own width. The
old cast silently truncated: at the ladder top the banked carry
wrapped to 1,215,752,192 bytes, an unpredictable 82.3x understatement
of what the leaf earned. The direction is the safe one (the ledger
never over-allows; a starved leaf banks LESS, never more), but the
v24 guarantee — a starved leaf banks one quantum toward one fat GSO
admit — silently broke across the whole band above 42.95 Gbit/s
(10 x u32::MAX), inside the ladder the project itself documents
(docs/USAGE.md's kb..tb grammar, "maximum 1tb").

The stale proof sentence inside `ledger_room`'s doc comment ("the
carry is at most one quantum (1e8)") had drifted with the ladder: it
stated the 1 Gbit/s class's bound while the 1 TB/s ladder shipped
above it. The multiply bound itself held at HEAD — the allowance at
the ladder top (the lone-drawer ceiling lane's whole budget, 1e11)
times the elapsed ceiling (2^24) is 1.678e18, an 11.0x margin under
u64's ceiling — but that margin was never named, and it is now.

The close (three pieces, each verifier-shaped):

- `ledger_note` saturates the room at the carry field's own width
  (`u32::MAX`) instead of truncating — the banked carry keeps its
  monotone earn/spend shape, a starved leaf at the ladder's top banks
  the honest widest value the packed word carries, and the clamp
  never bites below the field width (the v17 arithmetic is untouched
  in the sub-cap band). Widening the field was considered and
  rejected: the packed word is map state held in flight, and a layout
  change is a schema break the word's consumers did not sign up for.
- `enforce.rs` now sanitizes the policy row through math.rs's
  `sane_policy` — the burst clamp the block always ran, beside the
  rate half it never did: `rate_bps` clamps to `MAX_ENFORCABLE_RATE`
  (1e12, the mirror of the userspace `MAX_RATE`), each field clamps
  to its OWN bound (the old single-trigger shape rebuilt the row with
  a full-size burst even when only the rate drifted). This keeps every
  downstream law inside the bands their proofs name: the ledger's
  multiply stays 11x under the ceiling, the stockpile caps stay quanta
  of real ladder rates, and a drifted or hand-pinned row cannot
  inflate the buckets into a silent no-op limiter. The rate-0 block
  verdict reads the raw row (zero survives the clamp); the RECWN and
  pacing hint words stay raw reads — a hint is not an enforcement
  word.
- The pin (`drr_ledger_tests.rs::the_ledger_carry_saturates_at_the_field_width`)
  drives the 1tb row through the note rootlessly: saturation at the
  field width, the cap's conservation on the room, the re-anchor
  without growth past the field, and the sub-cap band banking the
  exact earned carry (1e7 x 7 epochs = 7e7, the v17 arithmetic
  verbatim). The mirror law pin (`math_tests.rs::sane_policy_clamps_each_field_to_its_own_bound`)
  holds the kernel-side ceiling against the userspace ladder top and
  the healthy-row pass-through.

docs/SAFETY_ANALYSIS.md gained the clamp family's rate member (the
trust boundary paragraph now names both halves); the stale proof
sentence in `ledger_room`'s doc now states the real bands.

## 2. The userspace finds that held (night-zen-lts-Z-4's other half)

- `/proc/mounts` paths arrive octal-encoded (`getmntent(3)`'s
  `\040 \011 \012 \134`), and `find_cgroup2_mount` returned the
  encoded bytes verbatim — a cgroup2 mounted under a directory whose
  name carries whitespace or a backslash came back as a path no open
  could enter, and the doctor's cgroup2 row reported a mount that was
  unreachable. `bpffs.rs` now unescapes the four named sequences
  after the whitespace split, with a truncated and non-octal tail
  passing through verbatim (the parser never invents a path the
  kernel did not print), pinned by
  `mount_path_unescapes_the_kernel_octal_set`.
- `overflow-checks = false` sat in `[profile.release]` without a
  stated reason (its neighbor `panic = "unwind"` carries one). Every
  counter fold the userspace runs is already checked/saturating/wrapping
  by law (rate_ring, render/session, terminal/beat), so nothing
  relies on an implicit wrap — the flag is now ON, commented: a
  future edit that forgets the discipline panics loudly instead of
  silently corrupting the ledger display, at a branch per checked op
  on a 50 ms frame cadence. Debug and test builds already ran with
  overflow checks (the dev profile default), so this closes the
  release-only gap only.

## 3. The probe finds that dissolved (the honest half of the record)

Four findings from the probe passes did not survive re-derivation at
the source. They are recorded here so the next audit does not re-litigate:

- The per-socket and flow-lane LRU misses allow (`socket_flow.rs:192`,
  `drr_flow.rs:328`). REAL, and deliberate: the comments name it the
  fail-open bookkeeping posture ("never drop on a map miss... the
  lane degrades best-effort, documented, never silently
  re-engineered"), consistent across both lanes and across the
  cookie == 0 fall-through. Changing it would override an owner-drawn
  design law — skipped, noted, not touched.
- `codeql.yml`'s mutable `@v4` tags. The workflow's own comment seven
  lines above the first `uses:` declares codeql-action the ONE action
  deliberately left on a moving tag (its value is tracking the current
  analyzers; SHA-pinning would freeze the security scanner itself,
  NIGHT-hunt-20). The SHA-pinning discipline's claim holds everywhere
  else (sampled ci.yml:84,95,122 — 40-hex pins).
- The `scripts/labs-exp` artifacts (`zelynic-fixed-cli-hardening-1.gz`,
  its b3sum, VERIFY_LOCAL_HARDENING_1.md) are not zombie debris: they
  are referenced by `verify-cli-ux.sh`, `verify-root-lane.sh`, the
  2026-11-13 structure-depth audit record, and .gitignore. Tracked
  lab evidence, in the IP-EVIDENCE pattern. Skipped.
- The `/tmp/zelynic.pid` symlink-race claim: nothing writes the file
  anymore — the product constant is legacy hygiene ("Remove legacy
  PID file if present (from old serve-child versions)",
  dispatch_common.rs), the sweep doc states "the file cannot come
  back: nothing writes it anymore", and the harness consumers only
  prove its ABSENCE. A fixed path is the contract (five consumers
  coordinate on it); mktemp-ifying would break the cleanup proof.
  No race exists; skipped.

## 4. Noted, priced, and left (the over-engineering guard)

- 64-bit cgroup ids truncated to u32 at the map-key boundary
  (`enforce.rs`, `mmspa_resolve.rs`, the observer): a real collision
  class on high-churn hosts, but the fix is a schema change across
  every map the datapath keys by id. Owner-scale; priced, not touched.
- The generation word is read up to three times per attributed packet
  (`mmspa_resolve.rs:161`, `drr_flow.rs:240`, `recwn_flow.rs:376`):
  one volatile Array read each — hoisting saves two loads at the cost
  of threading a parameter through three lane signatures the verifier
  shapes carefully. Risk outweighs the gain at 50 ms human cadence.
  Skipped.
- The per-frame /proc walk is uncapped (`src/ebpf/connections.rs`):
  a 100k-fd container stalls a frame. The pooled renderer and the
  bounded diff buffers keep the normal case flat; the extreme case
  degrades the frame rate, never crashes. Priced; skipped.
- The update-cooldown stamp is user-writable state under sudo
  (suppresses an update check for an hour; no privesc). Priced;
  skipped.
- `flow_is_sparse`'s u32 epoch cast wraps at ~13.6 years of uptime —
  one misclassified epoch per decade, in the documented safe
  direction. Left.

## 5. The LTS five, verdict table

| Pillar | Verdict | The evidence |
|---------|---------|--------------|
| Stability and crash | PEAK, one gem closed | The panic census outside tests: 41 unwrap/expect + 2 panic, every one test-gated or contract-safe (pool.rs:121, probe_role.rs:118, drift.rs:333, build.rs:353); no unreachable!/todo!, no unguarded indexing. The terminal guard family (fork-pipe watchdog child, async-signal-safe hup, Drop-ordered restore) is the best crash-restore design this auditor has seen. The one arithmetic truncation found is closed by this session's saturation. |
| Code hygiene | PEAK | Zero TODO/FIXME/HACK across the estate; five documented `#[allow(dead_code)]`; the 600-line owner cap and the 1000-line machine cap both hold on every touched file (math.rs 613, enforce.rs 588, math_tests.rs 480, drr_ledger_tests.rs 306, bpffs.rs 189); comments pure English (the language gate: 730 files, 0 findings). |
| Optimization | PEAK at the audited depth | The token-bucket core (split-multiply overflow guard, window-ownership CAS, bounded consume retry) is overflow-safe for ANY rate input by construction; the render loop is genuinely zero-alloc (pooled lines, capacity-surviving diff buffers); the frame A/B below pins the no-regression claim numerically. The three micro-opt candidates found are priced in section 4 and deliberately left. |
| Security hardening | ONE GEM CLOSED, rest peak | The security-3 trust boundary now covers both policy fields (rate + burst) with each field clamped to its own bound; the ledger field-width clamp closes the >42.95 Gbit/s guarantee break; the mount parser unescapes the kernel's octal set. The JSON parser (DEPTH_CAP 128 + 4 MiB byte cap), the QUIC bounded parse, and the update lane (curl subprocess, 15s max-time, sanitized tags) re-verified sound at HEAD. |
| LTS stability | HARDENED THIS SESSION | The saturation keeps the v24 guarantee monotone across the whole documented ladder for the long haul; overflow-checks close the release-only silent-corruption gap; the residual risks (section 4) are named with directions, none hidden. |

## 6. The verification record (mechanical, at HEAD)

- The eBPF object build (pinned nightly-2026-09-18, bpf-linker 0.11.1,
  bpfel-unknown-none release): BOTH objects green — zelynic-limiter
  and zelynic-observer — in 24.6s. The datapath changes compile clean
  against the aya-ebpf 0.3 stack (no `__multi3`-class relocation
  surprises; the saturation and the clamp lower to compare/select
  forms the verifier accepts).
- The full test suite (`cargo test --locked`, the ebpf feature on):
  1230 lib unit tests + 74 integration tests, ZERO failures. The
  three new pins run green by name:
  `ebpf::limiter::wiring::drr_tests::drr_ledger_tests::the_ledger_carry_saturates_at_the_field_width`,
  `ebpf::limiter::wiring::math_tests::sane_policy_clamps_each_field_to_its_own_bound`,
  `capabilities::bpffs::tests::mount_path_unescapes_the_kernel_octal_set`.
- The 10s frame A/B (NIGHT-hunt-7 protocol, fixed-seed LCG, stash
  before / unstash after): fps 4892.7 -> 4899.6 (+0.1%), density gini
  0.3372 -> 0.3372 (identical), frame entropy 3.3064 -> 3.3066,
  dirty cells 102.9 -> 102.9, bytes/frame 1919.0 -> 1919.0 — every
  visual metric byte-identical, every performance delta inside render
  noise. The changes are provably visual/performance-neutral, which
  is the correct result for kernel-side math and a startup-path
  parser.
- rustfmt --check clean on every touched file.

## 7. The session's change list

- ebpf/src/drr_epoch.rs — the field-width saturation in `ledger_note`,
  the stale proof sentence corrected.
- ebpf/src/math.rs — `MAX_ENFORCABLE_RATE` + `sane_policy`, the
  security-3 row sanitization's new home.
- ebpf/src/enforce.rs — the manual clamp block replaced by the
  `sane_policy` call, the trust-boundary comment stating both halves
  and the raw-read exceptions.
- test/ebpf/limiter/drr_ledger_tests.rs — the field-width pin.
- test/ebpf/limiter/math_tests.rs — the mirror-law + per-field clamp
  pin (and the item-use that keeps the shared copy's dead-code gate
  green).
- src/capabilities/bpffs.rs — the mount-path octal unescape + its pin.
- Cargo.toml — overflow-checks = true, commented.
- docs/SAFETY_ANALYSIS.md — the clamp family's rate member.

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
