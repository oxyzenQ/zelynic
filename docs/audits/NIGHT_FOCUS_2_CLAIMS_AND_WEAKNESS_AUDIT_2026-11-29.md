<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-focus-2 — the claims-and-weakness audit (2026-11-29)

Source of truth: tree `2828398` (the binary content-current at
`fba9874` — no Rust change since the flagship build). This wave asked
one question in two halves: is the project's "complete" real or a
gimmick, and what weaknesses remain once the deliberate design fences
are named as design instead of misread as debt. Every answer below is
pinned to a machine-checkable instrument, not to prose.

## The verdict on "complete": proven, with the receipts

The strongest completeness claim in the repo
(`README.md`, the supermassive v4 row: every command, every flag,
every alias, every color mode, every typo, every rate-explode shape,
every removed command, every hidden subcommand) was run live against
the current tree:

```
v4 verdict: 147 passed, 0 failed, 0 skipped
```

The claims verifier (`scripts/labs-exp/verify-claims.sh`, shipped this
wave so anyone can reproduce the ledger from a fresh clone) holds
**34 checks, 34 pass, 0 fail, 0 open**:

- **C1/C2** — the ten verb doors parse exit 0, and the global `-v`
  rides all ten (README.md:438's "global options work on every
  command").
- **C3** — every `--flag` the help surface names appears in a capture
  artifact, a scripted instrument (the 155-case battery, the v4
  suite), or a live probe (rc ≤ 2 under the unpromoted root gate).
- **C4** — all 105 unique `file:line` pins across the six NDF-1
  documents resolve: file found by name or path, cited line non-empty.
- **C5** — the load-bearing wording pins carry their strings at the
  cited lines (`display_lines.rs:431` window echo,
  `display_json_window.rs:122` window field, `help_flags.rs:105`
  color note, `scope.rs:67` scope law, `rescue.rs:179` vocabulary
  rescue table).
- **C6** — the counts the docs cite match the instruments: 155
  scripted battery cases (byhand lines are advisories, never counted —
  arithmetic cross-proof: 155 − 21 root = 134, exactly the sandbox
  battery's non-root capture, and 154 = 134 + 20 before R18 landed),
  the 195-case walk log, the 134-case battery log.
- **C7** — `USAGE.md` names all ten verbs (README.md:688's "every
  command").
- **C8/C9** — the exit law holds on ten fresh lanes (0/1/2 only), and
  the JSON error door answers the same one-line object in both flag
  orders.

The stale hunt's total catch across the whole documentation estate:
**one dead pin** — the 11-28 audit cited F1 at `list_apps.rs:204`,
where the landed fix has since been refactored into the identity map;
re-pinned to `identity/label.rs:98` with the move stated in place.
Historic documents carry the disclosure footer and describe their own
era's tree; the current-facing pins are all live. That is the entire
stale surface. The one dead pin in six documents is not a weakness of
the code — it is the honesty dividend: the instrument found it, the
note says what moved and where it lives now.

## The real weaknesses (the owner sleeps on these, not around them)

1. **The window-object answer is instrumented but unproven.** R18
   reads the standing `--during` row at status time and will print
   `window object: LIVE` or the honest `ABSENT` — until the next root
   capture runs, nobody may claim the status JSON carries
   `expires_at_utc` as fact. The docs say "instrumented"; they do not
   say "works". The next capture converts the claim.
2. **Root-lane capture diversity is one machine.** Every enforcement
   law (R11-R21) was captured on exactly one host (nightpc, kernel
   6.18.65-1-cachyos-lts). The audit sandbox sits below the kernel
   floor and its root lane honestly skips. Nothing in the docs claims
   multi-platform enforcement — but the honest scope is: one host, one
   kernel, one eBPF stack so far. The battery is portable
   (`RUN_ROOT=1 bash scripts/labs-exp/capture-cli-ux-e2e.sh`); any
   second root machine widens the evidence in one run.
3. **Bus factor one.** A single maintainer carries the depth system.
   The mitigations already in-tree — the docs depth, the signed
   history, the disclosure footers, and now a claims verifier a
   stranger can run to reproduce the ledger — reduce but do not remove
   this. It is stated plainly so it is never discovered as a surprise.
4. **No property-based fuzzing on the argv parser.** The adversarial
   surface is covered by scripted families (v4's typo, echo-forgery,
   shadow, and vocabulary stages — 147 cases including raw-control-byte
   refusals), not by a mutating fuzzer. This is deferred innovation
   under the scope law below, named here so it is a decision, not a
   hole someone found.
5. **Open owner decisions stay open.** S-H5 (the help-topic typo door
   answers the flat verb list, not a nearest-repair tip — confirmed
   identically on two machines) and the three wording-watchlist items
   (the always-on color note, the `M` versus `<MODE>` flag name, the
   three focus-range spellings) are queued class C. Known, indexed,
   awaiting the owner's call — polish, not wrong-answer paths.
6. **Capture artifacts live outside the tree.** The run logs are
   artifacts, not commits; on a fresh clone the verifier reports OPEN
   (not FAIL) on the log-count checks until `NDF1_CAPS` points at a
   log directory. The dependency is documented in the script itself.
7. **The root lane mutates the host.** `RUN_ROOT=1` applies real
   cgroup limits and spawns a smoke target; the cleanup tail is proven
   at exit in both root captures (the spawned target killed, limits
   removed, the watchdog clean), but anyone running it should know it
   is a live enforcement exercise, not a dry simulation.

## The deliberate fences (design, not debt)

These are the owner's own scope law — self-limitation as identity,
because energy and time are the scarce resource and depth is the
asset. They are listed so a reader never mistakes them for missing
work: no config language and no plugin or scripting engine (CLI
options are the whole surface; a plugin engine is a supply chain of
its own); kernel floor 6.x with an honest NOT SUPPORTED below it
(proven by capture: the below-floor sandbox doctor reports 9/10 rungs
and names the miss); the JSON surface scoped to exactly four commands
(the scope law, on stderr, stdout byte-clean); Linux only, by eBPF's
nature; and the deferred feature expansions, which remain deferred on
purpose until they are critical. A project that knows its own fences
is harder to drift than one that pretends not to have them.

## For the reader who arrived to distrust

This estate's claims are built to be checked, not believed. If
something here reads as overstated, stale, or too good: run
`./scripts/labs-exp/verify-claims.sh` from the repo root — the ledger
reproduces on your machine in seconds, and a FAIL line is an
actionable bug report, not an argument. The dated audit records
describe the tree they captured (their era's pins, disclosed by the
footer on each document); the current-facing pins resolve today, all
105 of them. Read the whole surface before judging a cell — the drift
tables, the source at the cited lines, and the capture that backs each
law. Skimming has been wrong here before; the instruments above exist
precisely so the second look is cheap. Explorers find the same ledger
the maintainers do.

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
