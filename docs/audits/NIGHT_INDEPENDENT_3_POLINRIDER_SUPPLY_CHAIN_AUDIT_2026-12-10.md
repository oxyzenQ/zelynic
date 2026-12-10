<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Night-independent-3: the PolinRider supply-chain audit (2026-12-10)

Scope: the whole tracked tree at the working head (built on top of
b9dba325, the 2026-12-10 maintenance squash), the GitHub estate via
the authenticated REST API (rulesets, run history, commit
verification), and the git forensics window the clone carries. The
mandate: prove, mechanically, that no PolinRider-class compromise
(malicious loaders, hidden padded payloads, identity-riding pushes,
branch-protection erosion) exists, and name every gap honestly.

Tools: git grep/ls-files (tracked surface only), python3 for the
lockfile dependency walks, the GitHub REST API with the owner's own
fine-grained token (read-only use), a depth-30 fetch for the recent
history walk, and the repo's own gates re-run locally
(`check-serde-independence.py`, `check-secret-names.sh`,
`sweep-cargo-workspaces.sh --check`).

## Task 1 verdicts — file system anomaly scans

| # | Scan | Verdict |
|---|------|---------|
| 1.1 | `grep -rE "(ethereum\|eth_\|web3\|helloipbot\|subprocess.*(node\|deno\|bun)\|os\.system)" --include="*.py"` over the tracked tree | **PASS** — zero hits. The whole tracked `*.py` set carries no blockchain vocabulary, no node/deno/bun invocations, no `os.system`. The only `subprocess` consumers are the local benchmarking and sandbox harnesses (`scripts/bench/benchmarking.py`, the sandbox/forensic scripts), each running pinned argv lists (`sleep`, `cargo`, kernel modules) — no constructed command strings, no remote fetches |
| 1.2 | `awk 'length > 500'` over every tracked `.js/.ts/.mjs/.json` | **PASS** — the tracked surface has exactly four such files (`.markdownlint.json`, `ebpf/bpfel-unknown-none.json`, and the two supermassive verifier ledgers). The long lines are the ledger's own prose values (verified: valid JSON, zero runs of padded spaces, no `node -i`, no remote fetch vocabulary). The only >500 hits with build output included were `proofs/target/debug/.fingerprint/*.json` — local, untracked, gitignored artifacts of this session's own test run |
| 1.3 | `.vscode/tasks.json` `runOn: folderOpen` | **PASS** — no `.vscode` directory exists |
| 1.4 | `package.json` postinstall / `conftest.py` loaders | **PASS** — neither file exists anywhere in the tracked tree; the repo has no npm surface at all |

## Task 2 verdicts — git forensics and branch protection

**Rewrite forensics.** The active `main-safety-oxyzenQ` ruleset
enforces `non_fast_forward` and `deletion` on `refs/heads/main` with
`bypass_actors: []` (read live from the API this session), so a
history rewrite cannot land today. The depth-30 walk shows a linear
history: 28 commits authored `rezky_nightky
<130107241+oxyzenQ@users.noreply.github.com>` and 2 authored
`Z User <z@container>` (finding F1 below). The bot's weekly squash
merges (`b9dba325`, `9777d16`, `8cf4156`) verify GPG-valid at the
API (`verified: true, reason: valid`).

**Ruleset ground truth (live API, 2026-12-10):**

| Requirement | Value | Verdict |
|---|---|---|
| `main-quality-oxyzenQ` bypass actors | `[]` (empty) | **PASS** — the owner's "no bypass, not even the owner" posture is real |
| `main-safety-oxyzenQ` bypass actors | `[]` (empty) | **PASS** |
| Require pull request before merging | active, `required_approving_review_count: 0` | **PASS** (zero-approval auto-merge posture — the unattributed-changes extra approval has no effect at zero approvals per GitHub's REST documentation, so the weekly lane's github.token merge is lawful) |
| Required status check | `build.sh check-all -q` (GitHub Actions) | **PASS** |
| Force-push protection | `non_fast_forward` rule | **PASS** |
| Branch deletion protection | `deletion` rule | **PASS** |
| Required commit signatures | **not configured** | **HONEST GAP (F2)** — no `required_signatures` rule; research commits ride unsigned |
| Extra approval for unattributed changes | `true` but inert at zero approvals | **NOTE (F3)** — kept on by GitHub default; it will bite only if a review requirement is ever added |

**Findings:**

- **F1 — stale sandbox identity inside history.** Commits `e28af4d`
  and `e4556d7` were authored `Z User <z@container>` (an earlier
  agent session that skipped the identity mandate). The date-based
  rewrite protection makes them permanent; the fix is forward-only
  and already in force this session (repo-local
  `user.name`/`user.email` set before the first commit; the session
  verify step prints the identity). No action possible on history,
  none needed for security — the identity is weak, not malicious.
- **F2 — research commits are unsigned.** The bot's squash merges
  are GPG-verified (`valid`), the owner's research commits are not,
  and no ruleset rule requires signatures. Options priced, none
  executed (owner call): enable `required_signatures` (breaks the
  unsigned research flow until the signing setup covers it), or
  accept as is.
- **F3 — the unattributed-changes flag.** Enabled by GitHub default;
  inert under the current zero-approval ruleset. Recorded so a
  future "add one required approval" decision also prices this
  flag's interaction.
- **F4 — the Actions-creates-PRs setting is OFF.** The live slot
  pass proved it: `gh pr create` under `GITHUB_TOKEN` returns
  `GitHub Actions is not permitted to create or approve pull
  requests`. Security-wise this is the stricter posture (automation
  cannot mint pull requests at all); operationally it is the one
  toggle the PAT-free Sunday lane still depends on (Settings >
  General > Pull Requests > Allow GitHub Actions to create and
  approve pull requests). Recorded as a named owner decision, not a
  gap: with it OFF the pull request is opened by hand and the merge
  door resumes on the existing PR.

## Task 3 verdicts — dependency and supply chain

| Check | Verdict |
|---|---|
| Lockfiles committed (root, ebpf, fuzz, proofs) | **PASS** — all four tracked; `git grep` confirmed no fresh-resolution path |
| Git-URL / path dependencies in any manifest | **PASS** — zero `git =` rows across all `Cargo.toml` files |
| Banned-crate posture | **PASS** — deny.toml bans the serde family (S1/X1), the nine night-supply-1 names, chrono; this session's new `check-serde-independence.py` gate now holds the same law on every committed lockfile (root/fuzz/proofs zero-family, ebpf inside the documented aya-build chain, parse canary anti-vacuous) |
| Pinned actions | **PASS** — every `uses:` in the estate is a full SHA pin (NIGHT-hunt-20 law); the maintenance checkout is the one deliberate `persist-credentials: true` exception, now riding the ephemeral `GITHUB_TOKEN` instead of a PAT (night-independent-4) |
| Secret surface | **PASS** — the `MAINTENANCE_PAT` seat is retired (owner cut the secret; `check-secret-names.sh` fails any stale reference by name); the canonical inventory is four secrets, every managed one documented and wired |
| Advisory nets | **PASS** — `cargo audit` over all four lockfiles rides every push (audit lane) and the Sunday AXP1-ZnQ pre/post verdict; `cargo deny` rides the maintenance validate job |

## Overall verdict

**PASS — no PolinRider-class indicator found.** No malicious
loaders, no padded payloads, no blockchain vocabulary, no VSCode
auto-run surface, no npm surface, no git-URL dependencies, no
bypass actors on either ruleset, force-push and deletion blocked,
the required status check armed, and the weekly automation now runs
on the ephemeral `GITHUB_TOKEN` under the same ruleset as everyone
else. Three honest residuals carry forward: F1 (stale identity in
history, forward-fixed), F2 (unsigned research commits, owner
decision), F3 (inert unattributed flag, recorded). The session's
own changes (night-independent-4 and night-independent-5) were
verified locally before this audit: the serde gate three ways
(positive, rogue consumer, parser canary), the freeze round live,
the proofs harness at 61 passed / 0 failed on the serde-free lock,
and every touched workflow through yamllint with zero new
actionlint findings.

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
