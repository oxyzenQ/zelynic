<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-dragon-fly-1 — CLI UX end-to-end audit verdict (the rev-4 capture, 2026-11-29)

Source of truth: two captures the owner ran on `nightpc` against the
`38e416a` tree (the GPG-signed head one commit past `6009695`, the
binary `local-pro-linux-amd64-v3-musl` v80.5.0-dragon.3 built by
`install-on-my-machine.sh` and landed on `/usr/bin/zelynic`):

1. the rev-4 manual's plain paste walk, unpromoted, kernel
   `6.18.65-1-cachyos-lts` — the whole help-surface ladder as realtime
   usage, no harness;
2. the one-shot battery `capture-cli-ux-e2e.sh` with `RUN_ROOT=1` —
   **154/154 cases captured**, exit codes only 0, 1 and 2, zero panics,
   the spawned-`sleep` enforcement smoke with full cleanup at exit.

Every finding below was verified against the rev-4 manual's drift cells
and the source before it was classified. This pass is the first whose
every captured cell already reads its documented expectation — the
night-focus-1..4 landings closed the drift classes the earlier
captures held open.

## Verdict

**Peak on every captured surface.** The count is honest and it is the
strongest one on record: the 154-case root battery plus the full
unpromoted walk produced zero wrong-answer paths — every error names
its crime and its repair in the documented voice, every success
round-trips its undo, both machines pin the same-byte and determinism
laws, and the root lane's enforcement cycle (apply, verify, the
per-socket qualifier, the during window, the honest tail) ran live
under euid 0 with the watchdog clean. What remains is not a product
defect: one capture gap now instrumented (the R18 case this audit
landed), one class C UX candidate awaiting the owner's call (S-H5),
and the three carried wording-watchlist items.

## The W-series, field-proven live on the root machine

| Law | Where the capture pins it |
| --- | --- |
| W1 — the window echo names the apply instant and echoes the operator's own spelling | R17: `window: lifts itself at 2026-11-29 14:25:47 UTC (30s)` — wall-clock UTC plus the exact `--during 30s` spelling, on the apply path |
| W2 — the rate ladder speaks bytes | the reference carries `Min: 1kb (1000 B/s, decimal SI)` on the owner machine (8 occurrences in the walk) |
| W3 — the scope note reads as a law | `--print-json arms the error door only (JSON reports: status, list-apps, eagle-eyes --depth, doctor)` — 11 captures, stderr only, stdout byte-clean |
| W4 — the policy row carries its own name | R14's `ee sleep --depth --print-json` row: `"target":"sleep","cgroup_id":8711,"name":"sleep"` — the matched name, not a census-walk comm, riding the full enforcement-stats and bypass-audit block (verdict `clean`, shadow 3%/3%) |

## The help verb estate, pinned on both machines

- `zelynic help` prints the whole reference byte-identical to
  `--help`; `help <verb>` prints that verb's own door; `help s`
  renders the canonical `Usage: zelynic strict` (nightpc hash pair
  identical, four-door hash `5af48b52…` four times identical; the
  audit sandbox's own hash pair matched the same shape under its own
  color capability — cross-machine hash equality is capability-bound
  by the color law, per-machine identity is the law and it holds).
- Determinism holds twice: `HELP-DETERMINISTIC` and
  `DOCTOR-JSON-DETERMINISTIC` on nightpc; G01/G02 in the sandbox.
- The unknown-topic door is the exit-2 usage block naming the verbs;
  the hidden vocabulary stays unnameable (`help __probe-serve` dies
  unknown); the JSON door answers the same one-line object in both
  flag orders (`--print-json help bogus` and `help bogus --print-json`).

## The error vocabulary sweep (the depth read)

The walk's unique `error:` first lines — about forty voices on the
owner machine — each match its documented crime: the unit ladder
(`unknown unit 'kib'/'xb'/'mbps'/'brave'`), the lowercase law
(`Invalid rate '1MB'. Use lowercase: …`), the rate bounds
(`500 B/s is below minimum`, `2.0 TB/s is above maximum`), the during
grammar (floor `1s`, ceiling `5y`, the unit grammar `s, m, h, d, mn, y`),
the focus and interval bounds, the container-URI and cg: prefix laws,
the sweep-vs-single-target laws, the retired-spelling doors
(`--no-probe`, `--allow-dangerous` die as usage-class errors whose tips
name the modern spelling), and the rescue lanes. Two lanes that look
like a conflict are two correct crimes for two different inputs:
`s --all brave` (no rate) dies on the unit ladder;
`s --all 500kb extra` (rate plus stray word) dies on the sweep grammar
with `drop '500kb', or drop --all`. Identical shapes on both machines.

## The blind spot — confirmed, then instrumented

R05/R10 ran `status --print-json` before the enforcement smoke and the
R-lane unstrict-ed right after the R17 during-apply, so the window
object (`during` + `expires_at_utc`, `display_json_window.rs:122`)
was still never captured at status time — the one blind spot NDF-1
named, now re-confirmed on the owner machine. This audit lands the
instrument: the battery gains R18 (155 cases total), which reads the
standing `--during` row at status time and answers in the log itself
(`window object: LIVE (the standing --during row carries
expires_at_utc)` or the honest `ABSENT`). Old R18-R22 ride R19-R23;
the byhand lines' own text already said the IDs move. The next capture
closes the question with bytes.

## Class C queue (owner decisions, not defects)

1. **S-H5 — the help-topic typo door skips the suggestion engine.**
   Confirmed identically on both machines: `zelynic blockk` answers
   `tip: some similar subcommands exist: 'b', 'block'` while
   `zelynic help blockk` answers the flat verb list with no
   nearest-repair line. The flat list is a usable hint, so this is a
   polish call, not a wrong-answer path: either run the topic resolver
   through the same suggestion engine, or accept the flat list as the
   topic door's voice and pin it.
2. **The wording watchlist carries open** (three items, all verified
   still present on the owner machine): the always-on color note
   (`help_flags.rs:105`), the `--color-mode M` flag-table name versus
   clap's `<MODE>` (`help_flags.rs:95` against the per-verb local
   help), and the focus range spelled three ways (`--focus <1s-30s>`
   at `help.rs:253`, `1s..30s` at `help_flags.rs:275`, `1s to 30s` at
   `surface.rs:333`).

## What survived with distinction

- Exit hygiene across the whole estate: only 0, 1 and 2 — no panic,
  no SIGPIPE kill (A05's broken-pipe law), no exit above 2 anywhere on
  either machine.
- The provenance chain reads live: `-V` carries the Depth-matrix with
  `commit-sig=verified` because `38e416a` is GPG-signed — the
  commit-signature state the P1 change added is field-proven end to
  end, and the machine doc (`doctor --print-json`) reports
  `kernel_floor_met: true`, `cgroup_v2: true`, ladder **10/10**,
  `ebpf_lane: source-built`.
- The root lane's honesty stack: the verify loop's burst note names
  the target's own history (`the bucket held 98.656 KB of its 1.0 MB
  burst at window start`), the per-socket qualifier rides its leg
  (`download 1.0 MB/s per socket, upload 1.0 MB/s per socket`), and
  the double-unstrict tail refuses honestly
  (`No active limits — nothing to remove` with the status tip).
- The color law where it matters: on a truecolor-capable TTY the
  16-rung still maps away every truecolor escape
  (`truecolor RGB escapes on the 16-rung: 0`), and the mono lane stays
  byte-clean (0 ESC).
- The watchdog stayed clean through the whole enforcement smoke, and
  the cleanup killed the spawned target at exit — the root lane owns
  its tail exactly as its contract claims.

## Next battery

155 cases. R18 answers the window-pair blind spot; everything else is
the owner's two decisions above. When both land (or are declined with
a pinned rationale), the CLI UX estate has nothing left queued — the
surface would then be watched, not worked, until the tree moves again.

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
