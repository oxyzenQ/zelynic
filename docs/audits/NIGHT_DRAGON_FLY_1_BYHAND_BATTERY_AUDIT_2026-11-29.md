<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-dragon-fly-1 — the byhand battery audit diff (root lane)

## 1. The artifact and its identity

The owner ran the full capture battery by hand on the night machine
(`nightpc`, CachyOS, kernel `6.18.65-1-cachyos-lts`, x86_64) and sent
the whole log back, exactly as the battery's footer instructs:

    sudo -v && RUN_ROOT=1 bash scripts/labs-exp/capture-cli-ux-e2e.sh

Binary under test: `/usr/bin/zelynic`, `v80.5.0-dragon.3`,
`Build: local-pro-linux-amd64-v3-musl (38e416a)`,
build-time `2026-11-29 14:21Z`, rustc 1.98.1, release profile
(opt-level 3, lto fat, codegen-units 1, strip). Cases captured: **155**
(root lane), plus the two BYHAND rows R22/R23 left unrun by design.

## 2. The verdict up front

**The CLI surface is contract-complete and behavior-stable: zero
binary regressions across the two same-day captures.** All 155 rows
match the source-code contract — 65 positive rows exit 0 with the
correct outputs, 90 negative rows exit 1 or 2 with the correct refusal
grammar (the exit ladder: refusal 1, unknown argument / malformed
value 2). Every diff between the new capture and the
`zelynic-ndf1-e2e-root.log` baseline resolves to one of three causes:
the battery's own case renumber, machine environment, or the
update-check throttle expiring between runs. None is a binary change.

## 3. The 154 vs 155 case-count truth

The baseline captured 154 cases; the new capture 155. The script
diff explains it: the battery gained the R18 status-verification step
("Old R18-R22 shift to R19-R23", the comment lives in
`capture-cli-ux-e2e.sh` before the R18 row) and the R21 interactive
guard row (`ee --focus 5s` against a non-terminal). The baseline was
therefore produced by the older battery revision, not a shorter
binary surface.

## 4. The one exit diff, resolved

The only exit-code diff in the whole set is R19 (`sudo zelynic
u sleep`): baseline exit 1, new capture exit 0. This is the renumber
artifact, nothing more: baseline slot R18 holds the unstrict output
("Removed 2 policies for 'sleep'") that the new battery prints at
R19, baseline R19's "No active limits — nothing to remove" is the new
R20, and baseline R20's `--focus ignored` guard text is the new R21.
The comparable rows match byte-for-byte in behavior: the unstrict leg
removes exactly 2 policies in both captures, the post-removal row
refuses with the same tip, and the guard row names the same
continuation rule. The new R18 row itself is a pure gain: the battery
now records the live policy before removing it, and its
`window object: LIVE` line proves the standing `--during` row carries
`expires_at_utc` at status time.

## 5. The fourteen output diffs, each resolved

- **E03** — `COLUMNS=88 LINES=33` set in the new run, unset in the
  baseline: a different terminal context. This one variable explains
  the adaptive box widths (R12 and the other rendered boxes) and the
  **D45** color decision — same binary, same `--verbos` tip text, the
  baseline's stderr ANSI colors gone in the new run; the refusal
  contract is identical minus the ANSI bytes.
- **D76** (`--check-update`) — the baseline caught the hourly
  throttle ("closes in 58 minute(s)"); the new run, more than an hour
  later, performed the real check and answered honestly:
  `Current: v80.5.0-dragon.3`, `Latest: v80.4.0`,
  `Status: current is newer than latest release`. The local build is
  ahead of the published release — the honest state until the owner
  publishes.
- **D78 / C03 / R06 / R07** — the process census moved with the
  machine: 70 → 74 cgroups, 4 → 5 live sockets (unprivileged) and
  6 → 7 (root). JSON top-level keys identical in both runs.
- **R17** — the `--during 30s` self-lift timestamp; wall-clock by
  design.
- **R18 / R19 / R20** — the renumber slot shift (section 4).

## 6. The enforcement smoke cycle (root lane, live kernel)

R01–R21 run the full loop against the real kernel and it is green end
to end: doctor reads `FULL-LIFE (eBPF objects: source-built)` with a
10/10 capability ladder; `strict sleep 1mb` lands in the kernel maps;
status reports the active limit in text and JSON (`watchdog`:
`clean`/`enforcing` as expected per row); eagle-eyes `--depth` renders
and its `--print-json` carries the target contract; per-socket mode
applies; unstrict removes exactly 2 policies; `--during 30s` lifts
itself on time; cleanup leaves zero BPF pins, no pid file, the test
cgroup removed, and dmesg clean over the last 200 lines.

## 7. The signature depth matrix: AUTHENTIC 6/6

    D0 runtime-identity   pass — rezky_nightky (oxyzenQ)
    D1 embedded-marker    pass — the masked authors layer binds to the manifest identity
    D2 anchor-integrity   pass — b3:acf8e138…862e657 recomputes from the masked payload
    D3 binary-self-hash   pass — b3:c43a4813…64be1726
    D4 object-integrity   pass — observer and limiter objects re-hash to their stamps
    D5 commit-signature   pass — commit 38e416a carries a GPG signature by the pinned maintainer key 47A50AEF4B65AAC2

## 8. The one honest flag: the tested binary's commit is not on upstream

`38e416a` (the stamp in every version report and the D5 verdict) is a
maintainer-signed commit that does **not** exist on `origin/main` —
the signature is authentic (D5 verified it against the repo's pinned
key, live), but the commit lives only on the night machine. The
upstream range that landed later (`de146c8..428be72`, then the
night-art-master-1 triple through `6393393`) touches documentation,
the assets evidence lanes, and `scripts/labs-exp/verify-claims.sh` —
no Rust or eBPF source — so the tested binary's code matches the
pushed head's code in substance. Still, for a final LTS evidence
chain the stamp should close against upstream: rebuild from a clean
checkout of the pushed head and reinstall, so `Build:` and D5 point
at a commit every verifier can fetch. One command, no code change.

## 9. What the 155-case capture does not cover

- **R22 (byhand)** — `ee cg:<ID> --depth --focus 5s` with a live ID
  from R06: the battery stays static, IDs move; owner-run only.
- **R23 (byhand)** — the fleet sweep `s --all 500kb` then `u --all`:
  destructive by definition, run only when accepted.
- The CI-owned legs (cross-distro musl, the nightly tiers) are the
  upstream side of the evidence and stand green at `6393393`
  (75 check runs success, 1 skipped, zero failures).

## 10. Final state

The night-dragon-fly-1 contract — every command, flag, alias, retired
spelling, error lane, and JSON shape the `--help` reference names —
is proven against the real binary on a real 6.18 LTS kernel, twice in
one day, with the diffs fully accounted for. The remaining distance
to "final" is owner-only: the clean-checkout rebuild for the
upstream-verifiable stamp, the two byhand rows when the owner accepts
their blast radius, and the publish decision for
`v80.5.0-dragon.3` against the `v80.4.0` release.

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
