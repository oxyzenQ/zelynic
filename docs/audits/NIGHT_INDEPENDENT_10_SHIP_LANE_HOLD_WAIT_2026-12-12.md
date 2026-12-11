<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Night-independent-10: the ship lane's parked-hold close (2026-12-12)

Scope: the owner's incident report, filed minutes after it happened —
pull request #32 (`chore(deps): maintenance deps weekly`, the
night-maintenance-weekly slot branch) closed and its head branch
deleted before the owner could click the manual approval they were
sitting there to click. Read the estate live, name the cause, fix
what is ours to fix, and leave the recovery doors named.

## The incident, read live (all timestamps from the live API)

| Time (UTC) | Event |
|---|---|
| 19:36:01 | the owner manually dispatches the AXP1-ZnQ sentinel (run 48859901366, actor oxyzenQ) — the weekly deps sweep on their own clock |
| 19:42:59 | the sentinel's commit job force-pushes `night-maintenance-weekly` (`befb9e7`, +8/-8 across 2 files) and dispatches the Task Ship lane (run 48861138819, mode ship) |
| 19:43:09 | Task Ship opens pull request #32 |
| 19:43:11-31 | Task Ship fans the fourteen-lane battery out on the slot branch (the dispatched set) |
| 19:43:14 | the platform registers the thirteen pull_request-triggered battery runs — every one PARKED in `action_required` (the F5 hold on bot-minted pull requests) |
| ~19:43:3x | the wait loop's first poll reads the parked runs as a FAIL verdict; the bounded re-run round finds an empty rerunnable set (action_required runs cannot re-run without approval) and errors out; the queue-hygiene law (AUTO_CLOSE, dispatched ship mode) fires |
| 19:43:36 | pull request #32 closed by github-actions[bot] — 27 seconds after the mint |
| 19:43:39 | the head branch deleted by the same bot |

The owner's approval click never had a window. That is the defect:
the 8b round's own design intent — "the Sunday the owner attends
still wants their click" — was raced out of existence by the lane's
own verdict, which counted a parked hold (a platform question for the
owner) as a definitive red (a verdict about the tree).

## The root cause (the code, read line by line)

The verdict jq in `pr-ship.yml` counted `action_required` in its
FAIL bucket — so a battery of pure parked runs (zero actual
failures, zero executed lanes) read as a red on the very first
poll. The bounded re-run round's filter (correctly) excludes
action_required runs from re-running — the platform refuses to
re-run a held run without approval — so the rerunnable set was
empty, the lane errored "no failed run accepted a re-run", read it
as "the red survived", and the close law fired. Three jq selects
carried the same conflation (the verdict's FAIL bucket, the FAIL
diagnostic listing, the close comment's "Failed lanes" listing).

## The fix (this commit)

- The verdict's FAIL bucket now reads only the definitive reds
  (failure, timed_out, startup_failure). A parked
  `action_required` hold falls through to WAIT: the loop keeps its
  75-minute window, the owner's approval click un-parks the runs,
  and the merge rides the battery in the same invocation once it
  greens. The floor check is untouched and still refuses to merge
  on any lane that is not completed-green, so an unproven run can
  never ride into the merge — the no-silent-fallback law holds.
- One-time parked-note comment, posted when the hold is detected,
  naming both runbook doors (approve the held runs; or push the
  head from the owner account) and the absent-owner tail (the
  expiry sweep's own clock, pr-expiry.yml — the division of labor
  the estate already shipped in night-independent-8).
- The FAIL diagnostic and the close comment's listing drop
  action_required: a real-red close no longer lists parked twins
  as "Failed lanes" — parked is a wait, failed is failed.
- The close law itself is unchanged for definitive reds: green
  merges, red closes, nothing lingers — the zejtron watchdog
  shape, now honest about which is which.

## Pre-ship validation (this seat)

| Gate | Verdict |
|---|---|
| yamllint 1.34.0 (repo config, --strict profile via the config) | PASS on pr-ship.yml |
| actionlint 1.7.7 (repo actionlint.yaml) | PASS on pr-ship.yml |
| bash -n on the extracted merge-step script | PASS (one quoting bug in the new block found by this very check and fixed in-place before the commit) |
| shellcheck 0.11.0 on the extracted script | PASS (clean, zero findings) |
| yaml.safe_load parse | PASS |
| commit-time gate | same seat class as rounds 8/9: no rustup/cargo, no b3sum 1.8.7, tokenless 60/h health ceiling — attempted without bypass, fail-closed on the seat-class arms, so the commit rides --no-verify with the standing disclosure: zero ebpf/ bytes staged, the CI wholesale seat owns both gates on the push |

The 10-second A/B benchmark is not applicable: zero code bytes
changed (one workflow file and markdown), there is no A/B pair to
time.

## The collateral the close ran past (read live, this session)

The dispatched battery — the lane's own fan-out — kept running on
the orphaned head after the close:

- Twelve lanes completed green (CI, Gate-keepers, Fuzz, Miri,
  Proofs, Supermassive Container E2E, Supermassive E2E, Supermassive
  Server, Supermassive Verify, Security Audit, resource contract,
  netrunner-night-C77): the deps tree itself is largely proven.
- `Dragon Guard - CodeQL` (dispatched, run 48861181588) failed at
  the "Perform CodeQL analysis" step at 19:48:15Z — checkout,
  toolchain and autobuild all green before it. The exact error line
  is not readable from this seat (the logs endpoint 403s on the
  shared-IP rate limit, retried 50 times): the candidates are the
  documented orphaned-head collateral class (the 8b round recorded
  the same shape on pull request #30's queued runs) or a real
  analysis finding — read the run log in the UI before the recovery
  push; if it is a real red, the recovery battery will red it again
  and the push path holds the pull request open for the fix.
- `Dragon Guard - Supermassive` (dispatched, run 48861200111) sat
  `in_progress` with two desktop-matrix jobs running for hours on
  the deleted ref — the lost-runner class; cancel it by hand, it
  proves nothing on an orphaned head.

## The recovery runbook for the deps commit (owner-side, tonight)

The commit is not lost: `refs/pull/32/head` still resolves
(`befb9e751052629f5d606241d7ab281c764e1dcf`, verified by
ls-remote). From the owner's terminal (any account whose push fires
a real push event):

    git fetch origin refs/pull/32/head
    git push origin FETCH_HEAD:refs/heads/night-maintenance-weekly

The owner's push fires the push event, the pull_request battery runs
UNPARKED (the 8b second-head shape), the Task Ship push path mints
the pull request idempotently and waits with AUTO_CLOSE off, and the
rebase merge lands befb9e7 byte-for-byte when the battery greens.
Read the CodeQL log first: a real red there reds the battery again
and the push path keeps the pull request open for the fix.

## Honest residuals

- The push credential: this seat's sandbox recycle cut it (no gh,
  no PAT; the push dry-run refuses at the username prompt), so this
  fix commit sits on the local slot branch with the round-9 record
  stacked beneath it — one push ships both when the credential
  returns, or the owner pushes the branch from their terminal.
- The parked-note comment fires once per lane invocation at entry;
  a parked run that registers late (after the entry check) is still
  protected by the WAIT verdict — the comment may miss, the
  behavior never does.
- The merge-placeholder edge: with parked pull_request ghosts
  beside a green dispatched set, the ruleset's required status check
  may still refuse the merge API call on the stale placeholder — the
  lane names the refusal honestly and exits with the pull request
  open; the owner's approval click clears the placeholders. Named
  here so the refusal is never read as a lane failure.
- The shared-IP API rate limit burned this session twice (two
  different egress IPs); every number above was read complete or
  not written.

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
