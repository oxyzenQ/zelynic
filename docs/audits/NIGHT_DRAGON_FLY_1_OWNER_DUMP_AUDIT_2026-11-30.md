<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-dragon-fly-1: the owner-dump audit (the 155-case battery + the hand walk, both against the dragon.3 flagship)

Date: 2026-11-30. The owner ran the rev-4 capture manual on their own
machine (nightpc, CachyOS LTS kernel 6.18.65, cgroup v2, eBPF floor
met 10/10 rungs) and sent back two captures: the ID-tagged battery log
(`capture-cli-ux-e2e.sh`, RUN_ROOT=1, 155 cases, binary
`/usr/bin/zelynic` v80.5.0-dragon.3 built at `38e416a`,
2026-11-29 14:21Z) and the hand-walk scrollback of the manual's paste
blocks. This audit diffs both against the rev-4 manual's laws and the
source at head `e0dab858` — the CLI estate is byte-identical to the
owner build's line (`git diff fba9874..HEAD -- src/cli src/commands`
empty, proven in the rev-4 freshness re-proof), so every law below is
source-checkable on `main`.

## The verdict

**The CLI UX surface is already peak masterclass LTS.** 155/155
battery cases conform to the rev-4 laws; the hand walk reproduces the
same shapes independently; exit codes stay in {0, 1, 2} across the
whole surface; zero panics; zero SIGPIPE kills; every refusal carries
a reason and a repair; every JSON report is one line, shape-valid, and
stderr-clean. The audit found **no runtime bug** — no wrong wording,
no broken suggestion, no contract leak, no determinism failure, no
privilege hole. What it did find is one provenance gap outside the
runtime surface (F1), one docs pin that a tty-attached session makes
look broken (F2, landed with this audit), and the already-open Class C
queue (F3). None of them blocks the LTS call; F1 is the owner's
decision.

## The math proofs (every number re-derived, none taken on faith)

- **The minimum boundary is inclusive and correct** (D55): `1000b`
  parses to 1000 B/s = exactly 1.0 KB/s = the documented minimum —
  the binary ACCEPTS it and proceeds to the honest root refusal;
  `500b` (500 B/s) and `0.9kb` (900 B/s) refuse with the min-rate
  voice. The bound is `>=`, not `>`, exactly as the help teaches.
- **The verify budget is arithmetic, not a claim** (R11/R15/R17):
  `3s at the limit + the burst` = 3 × 1.0 MB/s + 1.0 MB = 4.0 MB;
  the measured 3.9 MB rides under it. The 500kb run: 3 × 0.5 + 0.5 =
  2.0 MB budget, measured 1.8 MB. Both VERIFIED with the kernel
  ledger's refused-bytes as the enforcement proof.
- **Four surfaces, one counter chain** (R11 → R12 → R13 → R14): the
  apply echo, the status table, the eagle-eyes deep report, and the
  `--print-json` document all carry the SAME ledger: 4,009,452 B
  admitted (= "4.0 MB"), 2,621,400 B dropped (= "2.6 MB"), and the
  deep report's percentage re-derives exactly:
  2,621,400 / (4,009,452 + 2,621,400) = 39.53%. A human row, a TUI
  row, and a machine document agreeing byte-for-byte is the
  consistency proof the JSON contract exists for.
- **The window pair is epoch-coherent** (R17/R18): apply `--during
  30s` echoes `window: lifts itself at 2026-11-30 05:01:08 UTC
  (30s)` — the operator's own spelling, the night-focus-3 law; the
  status JSON three seconds later carries `end_wall_ns` =
  1796014868097367518 (= 2026-11-30T05:01:08Z, the same instant),
  `during: "27s"` (the remaining span), and `expires_at_utc` — the
  W1 pair LIVE on the owner machine, exactly the R18 battery lane
  landed for it.
- **The RECWN row is rate-derived and both captures are right**:
  the status row at rate 1.0 MB/s prints 200.0 KB and the JSON at
  rate 500 KB/s prints `window_bytes: 100000` — the source
  derivation `rate × 200 ms floor` (`recwn_window_bytes`) gives
  1,000,000 × 0.2 = 200,000 B and 500,000 × 0.2 = 100,000 B: two
  different instants, two different rates, both correct. The audit's
  own false alarm, dismissed by the source math — recorded here so
  the next reader does not re-suspect it.
- **Cross-machine mono determinism holds** (G01): the battery's
  `--help | sha256sum` = `616b9ee7…` — byte-identical to the rev-4
  manual's sandbox pin captured on a different machine, different
  kernel, different terminal. The piped, no-tty help is one
  deterministic byte string across machines.

## F2 — the hash "conflict" that is a law: the three-mode byte rule

The hand walk's G block (run inside the owner's interactive zsh,
stderr still attached to the tty) produced `c84e9cdc…` for the bare
pair and `5af48b52…` for the four-door pair — different from the
battery's pins on the SAME machine, binary, and day. The source
explains it exactly: `detect_capability` (`src/output/color.rs`)
probes **stderr**, not stdout — a piped help render in a terminal-
attached shell still sees the tty on stderr, walks the ladder past
the stderr gate, reads `TERM=xterm-direct`, and rides TrueColor, so
the piped bytes carry the ANSI spans. The battery's all-redirected
environment lands Mono at the stderr gate. Three deterministic modes,
one per (stderr-tty, env) shape — no nondeterminism anywhere:

| mode | stderr | TERM | help bytes | bare-pair hash |
| --- | --- | --- | --- | --- |
| captured/battery/sandbox | file | unset-irrelevant | mono | `616b9ee7…` |
| tty-attached pipe (hand walk) | tty | `xterm-direct` | truecolor spans | `c84e9cdc…` |
| forced mono | any | any (`NO_COLOR=1` / `--color-mode 0`) | mono | `616b9ee7…` |

The design is deliberate and documented in the output module's env
contract; `NO_COLOR=1` outranks the stderr probe (probe #2 before
probe #4). What WAS wrong is the manual: the G-section hash lanes
must pin `NO_COLOR=1` so the hash is environment-independent —
landed with this audit (the rev-4 manual's G block now rides the
forced-mono lane and states the three-mode law).

## F1 — the one real finding: the build commit is not publicly anchored

The binary prints `SIGNATURE: AUTHENTIC (6/6 depths verified)` with
D5 anchoring commit `38e416a` — but `git ls-remote` over ALL public
refs finds no `38e416a` anywhere: the commit exists only on the
owner machine. The tag `v80.5.0-dragon.3` points at `1e501ad6` (the
dragon channel's release line, deliberately separate from `main`),
and the build commit the binary embeds is not even on THAT line's
public refs. Consequence: no third party can `git verify-commit
38e416a` — D5's public verifiability is currently aspirational, and
the sig's own honesty ("verified against the repo's pinned public
key at build time") cannot be independently re-checked. The sig
mechanism is not at fault — it reports exactly what it verified;
the gap is that the verified object is unpublished. Action (owner's
call): push the dragon channel's build commits (or re-cut the
release so the embedded commit is public). Until then, this is the
one item standing between the surface and a fully externally
verifiable LTS claim.

## Per-section results (the battery, 155 cases)

| section | cases | result |
| --- | --- | --- |
| E environment | 4 | pass — provenance header complete, tools present |
| A help doors | 11 | pass — bare ≡ `--help`, broken-pipe exit 0, scope note one stderr line |
| B per-verb doors | 13 | pass — all ten verbs + `help` topic door, exit 0 |
| C JSON contract | 11 | pass — 4 reports valid; error doors one line; scope note rides |
| D rescue/wording/values | 86 | pass — suggestions, hard errors, unit ladder, during grammar, color laws |
| F env law | 7 | pass — NO_COLOR, COLUMNS, TERM=dumb, one-line JSON at width 40 |
| G determinism | 2 | pass — help pair + doctor JSON byte-identical |
| R root lanes | 21 | pass — enforcement VERIFIED, window pair LIVE, honest refusals |

Highlights the next reader should not miss:

- **R01 is the privilege-inversion law working**: `sudo --check-update`
  REFUSES (exit 1, `root refused — update check performs a network
  fetch, do not use sudo` + `tip: re-run without sudo`). The unpromoted
  D76 exits 0. Network fetches never ride root — the safety design
  proven live.
- **The suggestion engine teaches where flags live** (D33/D38):
  `--check-updat` → `a similar argument exists: 'zelynic
  --check-update'`; the `--` escape's `-V` → `'zelynic -V'` — the tip
  names the full command because the flag belongs to the root, not the
  verb. The sweep family (D21-D26) maps to `'strict --all'` /
  `'block --all'` / `'unstrict --all'` — composite repairs, not bare
  verb names.
- **The interactive gate has two honest clauses, both proven**: the
  battery's redirected-stdout geometry hit the stdout clause (`for
  scripts use 'zelynic status --print-json'`); the hand walk's
  `</dev/null` geometry hit the stdin clause (`the q/t keys would
  never arrive; run it with the keyboard attached`). Same gate, two
  capture shapes, each answered with the reason that shape actually
  has.
- **The cg: round-trip law surfaces honestly** (R13): the battery's
  spawned `sleep` resolves to the invoking shell's cgroup (the
  documented process→cgroup resolution), and the deep report says so
  — cgroup path, `command: /bin/alacritty`, the full 9-process census,
  and `act:` suggestions carrying the `cg:` prefix verbatim.
- **The unstrict exit pair** (R19/R20): removal rides stderr with the
  policy count; the already-clean repeat refuses exit 1 with
  `tip: try 'zelynic status'`; the fleet `unstrict --all` on clean
  exits 0 (`No active limits. Nothing to remove.` — the documented
  --all reset law). Three shapes, all deliberate, all honest.

## F3 — the already-open Class C queue (unchanged by this dump)

- S-H5: `zelynic help blockk` gives the flat verb list where the
  direct door gives the nearest-repair line — re-confirmed live in
  the hand walk (both shapes captured). The owner's call.
- The wording watchlist: the always-on color note
  (`help_flags.rs:105`), the `--color-mode M` vs clap's `<MODE>`
  flag-table name (D42 shows clap's spelling live), and the focus
  range spelled three ways. Still open, still Class C.
- Observations, no action: `"tip": ""` keeps the JSON error object's
  key shape constant (deliberate, machine-friendly); the per-socket
  bucket note rides the verify engine's own accounting (R15, VERIFIED
  regardless); the D75 `--focus ignored` echo fires before the root
  refusal (the honest-echo lane, correct order).

## Method

Both dumps were read whole: the battery by case ID (155/155 exit +
stdout/stderr read), the hand walk by needle pass over the scrollback
(scope note 11 rides, unknown-topic doors, S-H5 both shapes, the ESC
counters, the G hashes, the twin gate clauses, the cleanup tail). Every
claimed mechanism was checked against source at `e0dab858`:
`src/commands/help.rs`, `src/commands/help_flags.rs`,
`src/ebpf/display_recwn.rs` (`recwn_window_bytes`, `recwn_line`),
`src/output/color.rs` (`detect_capability`, the full probe ladder), the
window object's JSON builder. Provenance checked with `git ls-remote`
over all refs and the fetched tag set (`v80.5.0-dragon.1/.2/.3`,
`v80.5.0-simple.1`, `v9.0.0`). The benchmark rule is honored: this
task ships documentation only — no runtime code path changed — so no
10s A/B run is spent on it.

## The F3 landing — the same day, the class C queue closes (2026-11-30)

The owner approved the F3 queue ("fix ini sekalian"), and the three
items landed as micro-commits the same afternoon, verified by the
full suite (1227 bin tests + 74 integration, 0 failed) and the fresh
hash pins:

- **S-H5 closes (commit 176f3315)**: the help topic door parses the
  unknown topic against a fresh command tree — clap's own
  InvalidSubcommand candidates ride, the hidden ones drop (the Z9
  law), and the sentence comes from the shared law the JSON contract
  renders (the plural join lifted out of `clap_parts` into
  `subcommand_suggestion_sentence`, one source of truth for both
  doors and the JSON tip). Live shape: `zelynic help blockk` prints
  `tip: some similar subcommands exist: 'b', 'block'` — byte-identical
  to the direct door's tip on the same binary. The shared-engine
  invariant (the doors may never disagree) is what the fix locks;
  the candidate list itself stays clap's scorer's to move. Five new
  test pins ride: the singular join, the plural family, junk answers
  nothing, the hidden pair (`__probe-serve` exact and typo'd) never
  surfaces, flag-shaped topics answer nothing.
- **The color note stops lying (commit dfdba618)**: `Color output is
  always on` became `Color output follows the terminal — NO_COLOR=1
  forces mono` — the note now agrees with its own auto-fallback
  sentence and with the three-mode byte law this audit named.
- **The unification laws (commit f3a7a02d)**: the flag table's
  tokens ARE clap's value names now — `--color-mode M`, `--during
  DUR`, `--focus SEC`, `--interval SEC` — so the usage errors print
  the same token the reference prints (`<M>`, `<DUR>`, `<SEC>`);
  the positional shapes (TARGET/RATE/TARGETS) stay, pinned by the
  battery's D60/D61 grammar. The range token is `1s..30s` everywhere
  it renders — the root reference (was `--focus <1s-30s>`), the
  local help's doc comments (was `1s to 30s`), the interval twin
  (`1s..60s`, was `1s to 60s`). USAGE.md's `--color-mode` row says M
  and names the law. The two clap-prose test pins updated to the
  `<SEC>` shapes.
- **The pins moved with the wording, as pins must**: mono bare pair
  `616b9ee7…` → `83e044bd…`, mono four-door pair `941665a6…` →
  `9408d54f…` (the manual's G block carries both trees). The F1
  provenance item stays the owner's call — the dragon build commits
  are still unpublished as of this landing.
- **The proof block closes the queue on the owner machine
  (2026-11-30, 15:08)**: the corrected `f3-proof.sh` reports **15/15
  PASS** on the installed `v80.5.0-simple.1` — the five S-H5 door
  rows, the six watchlist rows, both mono pins and the
  `--print-json help` scope note. The correction itself is the
  three-mode byte law applied to the harness: the two hash rows now
  carry their own `NO_COLOR=1` guard, because the capability probe
  keys on stderr and the proof shell's stderr is a tty — an unguarded
  hash captures the styled bytes and reads a phantom miss
  (`c6d054bf…`, reproduced byte-exact by a sandbox pty harness: 210
  escape sequences against the mono lane's zero). The same block
  re-verified 15/15 on both sandbox tiers — the dev build and the
  owner's exact `pro-linux-amd64-v3-musl` alias build — the same two
  pins from either tier, the mono lane tier-independent, and the
  owner's manual one-liners answer the recorded values byte-for-byte
  (`83e044bd627fba95…`, `9408d54fdf18b8a3…`). F3 closes end to end:
  the tree, the binary that ships, and the machine that judges it.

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
