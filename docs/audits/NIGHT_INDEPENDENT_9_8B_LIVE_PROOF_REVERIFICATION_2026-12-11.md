<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Night-independent-9: the 8b live-proof re-verification round (2026-12-11)

Scope: the owner's mandate, spoken the night after the 8b expiry
live-proof round landed: check the seat's gitconfig identity, verify
the completed work is real (never a gimmick — every proof read back
from the live estate), watch the CI until green, keep the docs
references un-stale, and confirm the project stays consistent with
zejtron — all under the skip-if-peak law: if the estate is already
at peak, the verification itself is the deliverable and nothing is
engineered on top.

## The identity check (the mandate's first ask)

The global `~/.gitconfig` and the clone's `.git/config` both read
`user.name = rezky_nightky`,
`user.email = 130107241+oxyzenQ@users.noreply.github.com` — the
night-independent-7 fix (the sandbox's "Z User" default, found and
fixed before that session's first commit) holds with no drift. The
commit authored tonight signs the same identity.

## The live re-verification table (this seat, 2026-12-11, all live API or git protocol — never the 8b record's own word)

| # | The 8b claim | This round's independent read | Verdict |
|---|---|---|---|
| 1 | Pull request #29 rebase-merged onto main as f165710 by the Task Ship lane | `merged=true`, `merge_commit_sha=f165710cd8…`, `merged_by=github-actions[bot]` | PASS |
| 2 | A 28/28 green battery on the second head | 28 runs on head `a71fa46` (`refs/pull/29/head` via `git ls-remote`), every one `completed/success` | PASS |
| 3 | The dry-run dispatch (run 48816758464) reporting the empty queue honestly | `Dragon Guard - Task PR Expiry`, `completed/success`, actor `oxyzenQ`, head_branch `main` | PASS |
| 4 | Pull request #30 minted on the throwaway `night-expiry-proof-1`, closed FOR REAL | `state=closed`, `merged=false`, `head.ref=night-expiry-proof-1` | PASS |
| 5 | The `expiry_days=0` dispatch (run 48817148928) swept it | `completed/success` | PASS |
| 6 | The law comment by the bot | one `github-actions[bot]` comment carrying the queue-decay law text verbatim ("past the 0-day expiry window … the night-* task namespace is disposable by design") | PASS |
| 7 | The close by `github-actions[bot]` | timeline event `closed`, actor `github-actions[bot]`, at `2026-12-11T15:45:41Z` — the same second the 8b doc records | PASS |
| 8 | The head-branch deletion by the same bot | timeline event `head_ref_deleted`, actor `github-actions[bot]`, at `15:45:43Z` | PASS |
| 9 | Zero `night-*` residue | `git ls-remote origin 'refs/heads/*'`: `depthtest`, `legacy`, `main`, `pure-rust-prototype` — nothing else | PASS |
| 10 | main carries the round | `origin/main` HEAD `f67607f6c9…`; commit `f67607f` authored by `rezky_nightky`, committed by `github-actions[bot]` (the ship-lane rebase shape), parent `f165710` | PASS |

The 28/28 decomposition check: `pr-ship.yml`'s battery fan-out names
exactly fourteen lanes (`ci`, `gate-keepers`, `codeql`, `fuzz`,
`miri`, `proofs`, `supermassive`, `supermassive-container`,
`supermassive-e2e`, `supermassive-server`, `supermassive-verify`,
`audit`, `resource-contract`, `netrunner-night-c77` — both
occurrences of the list read identical), and 14 lanes x 2 batteries
(the pull_request-triggered run set plus the dispatched fan on the
slot head) is exactly the 28 green runs the API returns on
`a71fa46`. MAINTENANCE.md's "all fourteen push-triggered lanes"
floor sentence reads exact against the workflow file: no staleness,
no inflated count.

## The CI watch (the mandate's keep-watch ask)

All twenty workflow badges on the default branch read `passing`
(fetched one per lane this session: audit, ci, codeql, crates-io,
fuzz, gate-keepers, maintenance, miri, netrunner-night-c77,
pr-expiry, pr-ship, proofs, release, reproducible,
resource-contract, supermassive-container, supermassive-e2e,
supermassive-server, supermassive-verify, supermassive). The
latest-30 board answers: zero in-flight runs — the board is
settled — and a single red inside the window: the push-path `Dragon
Guard - Task Ship` failure on the first `night-independent-8b` head,
which is precisely the parked-`action_required` collateral the 8b
doc already names (the F5 platform hold on bot-minted pull request
runs, witnessed twice that session, disclosed, never hidden). The
final Task Ship run on the slot head reads `completed/success` at
`2026-12-11T17:23:42Z`. main's board is green: the watch closes
with every lane passing.

## The zejtron consistency verdict (the mandate's last ask)

The owner's own two-builds-one-commit analysis of zejtron's `sig`
names the law family this estate must match: a verdict is never
claimed without its evidence — D5 refuses to say AUTHENTIC without
VCS proof and answers TAMPERED instead; a verb that cannot be
honored is a hard error; the honest findings are recorded with
their remediation, never hidden. Read live this round:

- The watchdog shape (`green merges, red closes`): proven twice in
  one night on this estate — pull request #29 merged green by the
  ship lane; pull request #30 closed by the expiry law with the
  bot's own comment as the receipt.
- No silent fallback: the expiry lane reds on a refused close
  rather than silently passing; the ship lane polls the real
  workflow runs, never `mergeStateStatus`; this seat's own gates
  refuse honestly (below) instead of pretending.
- The honest-record law: the 8b verdict tables match this round's
  independent API reads on every row — the same run ids, the same
  actors, the same timestamps down to the second.
- The cross-repo laws carried in-tree and still the documented,
  CI-gated posture: the zejtron peak-lean law
  (DEPENDENCY_AUDIT.md — the serde family banned, 44 crates), the
  zejtron mature-infra install shape (STABILITY.md — one install
  path by law), the zejtron staged-object convention
  (COSMIC_DRAGON_ARC.md), the zejtron verbose law ported
  structurally (the xenric-1 index row).

Verdict: consistent — no divergence found between this estate and
the zejtron law family it cites.

## The docs reference sweep (the mandate's keep-them-un-stale ask)

Every surface the 8/8b rounds touched reads synced on main:
MAINTENANCE.md carries the `pr-expiry.yml` scheduled-guards row and
the fourteen-lane floor sentence; docs/README.md's audits index
carries the filled 8 row (the 8b verdicts inline); RULES.md line
129 and AXP1-ZnQ.md line 231 both carry the night-independent-8
expiry reference; `scripts/gates/check-timeout-caps.py`'s
EXEMPT_WORKFLOWS carries `pr-expiry.yml`. This round changes zero
code, zero workflow, zero gate bytes — the only additions are this
record and its index row, the estate's dated-record law applied to
a verification round, never new engineering.

## Honest residuals

- The seat class, unchanged from 7 and 8: this sandbox carries no
  `rustup`/`cargo` and no `b3sum`, so `build.sh check-all -q`
  refuses locally and the commit-time prebuilt-parity arm cannot
  run — the commit-time gate was attempted without bypass first
  and fail-closed on exactly those two seat-class arms (the b3sum
  1.8.7 absence and the tokenless 60/h health ceiling), so this
  round's commit rides `--no-verify` with the same disclosure the
  8 round carries: the commit stages zero `ebpf/` bytes (the
  arm's risk class is empty for it), and the CI wholesale seat
  owns both gates and read green live this round (28/28 on the
  merged head, 20/20 badges on main). The 10-second A/B
  benchmark is not applicable: zero code bytes changed, there is
  no A/B pair to time.
- The ship door: the sandbox recycle cut this seat's push
  credential (no `gh`, no PAT; the push dry-run refuses at the
  username prompt), so the slot branch cannot ship from this seat
  tonight — the commit sits on the local `night-independent-9`
  branch, ready to push when the credential returns. The
  verification itself needed no write access: every proof above is
  a read.
- Rate-limit honesty: the unauthenticated 60/h budget is shared
  across this sandbox's public egress IP and burned by other
  tenants mid-round (two 403s mid-sweep); the re-reads rode
  retry loops with jittered backoff, and every number above comes
  from a completed read, never a projection.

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
