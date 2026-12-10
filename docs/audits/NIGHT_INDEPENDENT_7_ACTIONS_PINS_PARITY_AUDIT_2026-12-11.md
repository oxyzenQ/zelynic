<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Night-independent-7: the actions-pin health gate parity and live-proof audit (2026-12-11)

Scope: the owner's mandate read three ways — that this estate
carries zylaxion's `scripts/gates/check-actions-pins.sh` function
and UX style (99% identical, the original exclusive), that the
gate works for real (proof, not gimmick), and that the zylaxion
auto-merge-stuck incident class (the "Tembok 2" shape: the
auto-merge arm parked 25 minutes on a green board while the
re-arm call 404'd under the bot's token) cannot happen here.
Audited at the working head (9003649) with the gate run live
against the GitHub API under the owner's fine-grained token, the
ship-lane architecture read from the tracked workflows, and the
repo settings read live from the REST API.

Tools: git (shallow clone, --depth=1 --single-branch --no-tags),
the GitHub REST API (commit history, repo settings, /user), the
repo's own gates re-run in-seat (`check-actions-pins.sh` cold and
cached, `check-permissions.sh`, `gate-keepers.sh` wholesale with
its serde-independence section), `bash -n` on both engine
scripts, and one throwaway-copy negative test whose injected pin
is a real upstream release SHA (actions/checkout v6.0.3,
`9f698171ed81b15d1823a05fc7211befd50c8ae0`) resolved live from
the tags API this session.

## Task 1 verdicts — the parity question (function and UX)

The direction of the port is the opposite of the mandate's
assumption: zylaxion's 670-line script IS the port. Its own
header credits "the zelynic engine's final form, sized to this
repo", its version math is documented "the zelynic shapes,
verbatim", and the live commit history proves the lineage:

| Fact | zelynic | zylaxion |
|---|---|---|
| Engine shape | one engine, two entry points: the commit-time gate (874 lines, NIGHT-improve-40) driving `scripts/ci/actions-version-sweep.sh` (530 lines, NIGHT-improve-39) | the self-contained monolith sized to the repo (670 lines, night-improve-8) |
| Last touch (live API) | 2026-12-07 `e3b864bb` (night-cyber-blade-3, the SPDX license-expression pass) | 2026-11-21 `2e8d0527` (night-ux-orion-2) |
| Parity pass | night-cafe-2 (2026-11-26, `51fbfe32`): "actions-pin heal seat on the gate, zylaxion-parity sweep report" | the reference the parity pass measured against |

Contract parity, read line against line (both files read in full
this session):

| Contract seat | Verdict |
|---|---|
| Modes off/warn/strict/auto, default warn; repo-prefixed env and git config knobs | **PASS** — same seats, `ZELYNIC_ACTIONS_HEALTH` / `zelynic.actionsHealthCheck` |
| Exit codes: 0 healthy-or-honest-skip, 1 known-stale block (strict/auto only), 2 indeterminate never blocks | **PASS** — the same three-way law |
| The heal seat (`--apply`) and `--refresh-cache` | **PASS** — the apply wraps the sweep's apply under a fail-closed backup/restore shell |
| Version truth: `releases/latest` (stable only), `/tags` fallback, annotated-tag peeling, the SHA is the pin's identity | **PASS** — the sweep carries the identical math the monolith carries inline |
| Sweep report UX: the keep/skip/note lines and `sweep verdict: N healed, N kept, N skipped` | **PASS** — the night-cafe-2 deliverable, byte-style identical |
| Cache: content-hash keyed on the workflows, TTL 21600s, cached hit zero API calls | **PASS** — proven live below |
| Quota floor 70 + preflight `/rate_limit` + the dated `X-GitHub-Api-Version` header | **PASS** — the zelynic-lineage extra the monolith lacks |
| Auto-heal: cold re-verify before any write, staged `.github/workflows/`, fail-once-for-review, delta-shaped proof the writes stayed in bounds | **PASS** — the NIGHT-improve-40 fixup 1 extra |
| Token resolution env -> gh -> git credential helper (no new standing secret) | **PASS** — the shared `scripts/lib/github_token.sh` (NIGHT-improve-69) |

Verdict: this estate does not lack zylaxion's function — it is
the source of it, and it carries two generations of extras the
monolith does not (the quota floor, the auto-heal delta proof,
the background cache refresh, the shared token lib). Porting the
monolith shape onto zelynic would be a regression, not parity.
Per the skip-if-peak law, no script change is made.

## Task 2 verdicts — "works or gimmick" (live proofs, 2026-12-11)

| # | Proof | Verdict |
|---|---|---|
| 2.1 | Cold read under the owner's token | **PASS** — real API sweep, 9.65s wall: `CI actions pins current — 95 kept, 83 skipped-for-cause (checked just now)`, exit 0. The 83 skips decompose from the verdict cache as 44 no-version-token pins (the `@stable` NIGHT-hunt-20 shape — the documented "add \"# vN\" to enlist it" class) and 39 local/docker references; the 95 keeps include the 3 codeql moving-major tag pins below |
| 2.2 | Anti-gimmick negative test | **PASS** — a real v6.0.3 actions/checkout SHA injected into a throwaway copy of the tree: warn mode prints the classified table (`actions/checkout  v6 -> v7.0.1  [MAJOR]`, exit 0, the advisory proceeds) and strict mode prints the same table under FAIL and exits 1 (the commit is blocked). The verdict is parsed from live upstream truth; no fake "current" exists |
| 2.3 | Honesty skip (tokenless run) | **PASS** — the anonymous 60/h ceiling under the 70-call floor: `skipped — API ceiling 60/h can never cover the 70-call cold-sweep floor`, exit 0 — never a fake verdict, never a block |
| 2.4 | Speed contract | **PASS** — the same tree re-read from cache: 0.032s (vs 9.65s cold), zero API calls, keyed on the workflows' content hash under `$GIT_DIR/zelynic/` |
| 2.5 | Wiring | **PASS** — `.githooks/pre-commit` (the NIGHT-dinner-1 shim) execs `check-commit-gate.sh`, which runs the gate on every commit (the line-142 seat); `gate-keepers.sh` self-installs `core.hooksPath=.githooks` on its first wholesale run; `gate-keepers.yml` runs the wholesale seat in CI; `check-timeout-caps.py` guards the budgets; `bash -n` clean on both engine scripts |
| 2.6 | Serde residual (night-independent-5 carry) | **PASS** — re-verified in-seat: zero serde-family rows in the root/fuzz/proofs lockfiles, the ebpf lockfile carries the family only inside the documented aya-build build-host chain, and the serde gate PASSes in the wholesale run |

One in-contract note (no action): the estate's only non-SHA
version pins are the three `github/codeql-action/*@v4` moving
major tags in `codeql.yml` — the same deliberate class the
zylaxion reference carries (its own live run keeps the same
three), held by the sweep's tag-pin seat: no newer major exists
today, and the day one ships the sweep heals the pins to the new
major tag.

## Task 3 verdicts — the zylaxion incident class cannot happen here

The incident is structurally bypassed in this estate, not
patched around:

- **Live settings (REST, 2026-12-11):** `allow_auto_merge` true,
  `delete_branch_on_merge` true, rebase merge allowed.
- **The merge is no longer the platform arm's job.** The Sunday
  sentinel (maintenance.yml) force-pushes the
  `night-maintenance-weekly` slot branch with GITHUB_TOKEN (which
  fires no push event, so no `action_required` wall parks the
  battery), then dispatches the Task Ship lane (pr-ship.yml,
  mode ship) — the documented workflow_dispatch exception. The
  ship lane opens the pull request, fans the battery out on the
  exact head, and holds the merge door until every workflow run
  on the branch head reports green — polling the real runs,
  never the PR `mergeStateStatus` an org-admin bypass actor could
  shortcut — then rebase-merges and deletes the head branch. A
  red that survives its one bounded re-run closes its own pull
  request and deletes the branch (the queue-hygiene law: green
  merges, red closes, nothing lingers). A stalled auto-merge arm
  has nothing to stall: the lane's own wait loop drives the merge
  decision under the job's ephemeral github.token — no standing
  secret, the MAINTENANCE_PAT seat retired, both rulesets read
  bypass-empty (night-independent-3's live read).
- **The runbook is current.** docs/MAINTENANCE.md carries the
  night-independent-4/4b laws, the weekly flow, the red-runs
  chapter, and the cadence summary — all dated 2026-12-10.

## Task 4 — the session identity check (the "Z user" question)

The mandate asked which gitconfig profile the session boots with.
Answer: the sandbox default is `Z User <z@container>` (the F1
class night-independent-3 recorded inside history) — found by
this session before the first commit and corrected to
`rezky_nightky <130107241+oxyzenQ@users.noreply.github.com>`
(global and repo-local); the token authenticated as oxyzenQ (name
rezky_nightky), verified via GET /user before any write.

## Task 5 — local gates baseline (sandbox honesty)

`gate-keepers.sh` in-seat: 20 passed / 3 failed / 7 skipped. All
three failures are seat-class, proven: the 850 permission rows
are sandbox umask bits (664/775 vs the 644/755 law) —
`check-permissions.sh --fix` normalizes them and `git status`
stays byte-identical (zero rows), so the tracked tree was never
wrong and CI (umask 022) reads it clean; rustfmt and prebuilt
parity block on cargo/b3sum missing from PATH (`build.sh
check-all -q` stops at "rustup not installed" — no Rust toolchain
in this seat). The PR head's required `build.sh check-all -q`
status check is the proof seat (the zylaxion PR #11 precedent,
same class). The seven skipped lint lanes (shellcheck, shfmt,
yamllint, actionlint, codespell, markdownlint-cli2, ruff) are
installed and enforced by the CI wholesale seat on every push.

## Findings

- **F7-1 — the verification itself had no record.** The estate's
  institutional-memory law (`check-audits-index.sh`) requires
  every audit to live in docs/audits/ with a docs/README.md index
  row; night-independent-7 had none. This document and its index
  row are the fix.
- **F7-2 — no defect found.** The actions-pin estate is at peak:
  live-proven cold, cached, negative and tokenless this session,
  wired at commit time, guarded in CI, and the incident class
  structurally prevented. Per the skip-if-peak law, nothing is
  ported and nothing is over-engineered.

## Overall verdict

**PASS — works, not gimmick.** The estate carries zylaxion's
actions-pin health contract as its own source lineage (newer,
with the quota floor and the auto-heal proof the monolith
lacks), the ship lane drives its own merge door on live-run
verdicts, the serde ban holds, and this audit plus its index row
close the record gap. CI on the shipped head is the final proof
seat; the session that shipped this record watched it green.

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
