<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Maintenance Playbook (owner)

The recurring work that keeps zelynic trustworthy as critical
infrastructure. Everything here is either already automated (this doc
tells you where the automation lives and what to do when it fires) or
is a short manual ritual with a fixed procedure. Nothing on this page
requires improvising — a maintenance task that needs a decision made
from scratch is a signal to write the decision down first and only
then act on it.

## 1. Secret inventory

Three secrets carry the pipeline. Each has a defined rotation path and
a blast radius; none should outlive its purpose.

| Secret | Where | Scope | Blast radius if leaked |
|--------|-------|-------|-----------------------|
| `GPG_SUBKEY_SEC` | repo Actions secrets | the release-signing identity: the ASCII-armored SIGN-CI subkey export only, pinned by full fingerprint `04A4E2E83F008DB5EDD3E3C8FE651912005874A7` (primary `42A3 798A 67CA A831 A6B3  A926 9877 FF11 4331 17A3` stays vault-side) | forged release artifacts — the highest-value target in the project |
| `GPG_SUBKEY_PW` | repo Actions secrets | passphrase for the SIGN-CI signing subkey | useless without the key; still rotate together with it |
| `CRATES_IO_TOKEN` | repo Actions secrets | crates.io **publish-update** scope (NIGHT-dinner-1) | a bad crate version upload; crates.io versions are permanent — yank, never re-upload |
| `GITHUB_TOKEN` | automatic per-job | per-workflow, scoped by each job's `permissions:` block | nothing to rotate; the least-privilege `permissions:` on every job is the control |

night-independent-4 (2026-12-10): the `MAINTENANCE_PAT` seat is
RETIRED. The owner cut the repo secret and emptied both rulesets'
bypass lists — no actor stands above the rules anymore — and the
whole ship path (slot-branch push, pull request, battery dispatch,
merge, head-branch deletion) now runs on the per-job `GITHUB_TOKEN`
alone. The platform math that makes that safe: the ruleset requires
zero approving reviews, and the `require_extra_approval_for_
unattributed_changes` extra approval has no effect when a ruleset
requires zero approvals (the official REST documentation), so the
merge is held by exactly one thing — the required
`build.sh check-all -q` status check — which the battery proves
green before the Task Ship lane ever calls the merge endpoint. A
GITHUB_TOKEN push fires no push event, so the battery reaches the
bot's own head via the documented workflow_dispatch exception: the
commit job dispatches `pr-ship.yml` (mode `ship`) after its
force-push, and the ship lane fans the battery out on the slot
branch. ONE repository setting completes the PAT-free path and is
the lane's only remaining external dependency: Settings > General >
Pull Requests > **Allow GitHub Actions to create and approve pull
requests** must be ON — org-gated (the repo checkbox is grey until
the ORG level enables it: Organizations > Settings > Actions >
General > Workflow permissions), verified live on 2026-12-10 when
the ship lane minted pull request #25 as `github-actions[bot]` the
moment the org toggle landed. With it OFF the pull request is
opened by hand on the slot branch — the merge door resumes
idempotently on the existing PR.

ONE platform guard rides behind that toggle (the same pass caught
it live): the pull_request-triggered battery runs on a
GITHUB_TOKEN-minted pull request are parked in `action_required` —
they never run without an approval click, the bounded re-run
refuses them (night-independent-2's law), and since
night-independent-10 (2026-12-12) the verdict treats a parked hold
as a wait, never a red: the pre-fix verdict closed pull request #32
27 seconds after the mint on parked runs alone (2026-12-11), racing
the attending owner's documented approval click. Owner-priced runbooks (2026-12-10, audit finding
F5): (a) a MINIMAL fine-grained PAT with ONLY Pull requests: write
opens the Sunday pull request — no Contents (cannot push main or
merge), no bypass membership, PRs trigger runs normally; or (b)
keep the pure-GITHUB_TOKEN path and approve the held runs inside
the ship lane's wait window (75 minutes; the lane posts one comment
naming the door, and the merge rides the battery in the same
invocation once it greens). The gate `check-secret-names.sh` now fails on any stale
`MAINTENANCE_PAT` reference by name.

Rotation procedures:

- **GPG pair**: the master key generates a fresh signing subkey,
  publishes it to the keyserver, and the workflow secrets are updated.
  Signatures from the old subkey remain valid forever (see
  [VERIFY_RELEASE.md](VERIFY_RELEASE.md) § signing key expiry policy).
  The weekly `gpg-key-check` job in
  [`.github/workflows/maintenance.yml`](../.github/workflows/maintenance.yml)
  warns 30 days before any subkey lapses — treat that warning as the
  rotation trigger, not a suggestion.
- **CRATES_IO_TOKEN**: crates.io Account Settings → API Tokens →
  revoke + generate. Keep the **publish-update** scope (the crate name
  exists since 2026-09-27; publish-new rights would only widen the
  blast radius). Update the repo secret in the same sitting.
- **MAINTENANCE_PAT** (retired, night-independent-4): nothing to
  rotate — the secret is cut and the lane runs on `GITHUB_TOKEN`. If
  a stale reference ever reappears, `check-secret-names.sh` fails the
  push with the file and line.

## 2. Scheduled guards (what fires when, and what to do)

| Workflow | Cadence | Watches | On failure |
|----------|---------|---------|------------|
| `audit.yml` — Dragon Guard - Security Audit | every push/PR (unfiltered since night-dragon-maintenance-2; the weekly clock retired by night-fly-1) | `cargo audit` (RustSec) over all four committed lockfiles (root, `proofs/`, `fuzz/`, `ebpf/` — night-supply-1) + `cargo deny` (licenses/advisories) over the root tree | Observation-only by design: read the advisory, decide patch-vs-accept, record the decision in the audit trail. A red is information, not an emergency — the scan rides every commit it scans |
| `codeql.yml` — Dragon Guard - CodeQL | every push/PR (night-fly-1) | CodeQL security analysis of the userspace tree | Triage the alert; a confirmed finding gets a dated audit doc + a fix commit in the same task |
| `fuzz.yml` — zelynic - Fuzz | 60s/target on every push + PR; deep session via the dispatch button's `deep` input (600s/target, night-fly-1) | `cargo fuzz` over the three hostile-input parser surfaces (/proc/net rows, --during grammar, comm sanitizer), corpus cached between runs, seeds committed under `fuzz/seeds/` | A crash is a parser bug: fix the parser to return the named error, never the panic; the failing input rides the CI log |
| `maintenance.yml` — Dragon Guard - AXP1-ZnQ Supply-Chain Sentinel (AXP1-ZnQ = Architect's eXecution Protocol 1) | weekly (Sun 10:00 WIB) | RustSec advisory DB over all four lockfiles (pre-pass scan + post-sweep verdict), the registry sweep, GPG subkey expiry (30-day warning), and the repos-for-ci catalog refresh — the address pool re-probed alive AND fresh after the dependency update, tombstoned and rewritten by the AXP1-ZnQ refresher (night-learning-into-darkness-1, [docs/AXP1-ZnQ.md](AXP1-ZnQ.md)) | Scenario A (fixable): the sweep cleared it — green, the fix ships in the same run. Scenario B (unfixable): the job fails hard, CALL OWNER — the commit lane stays gated. The GPG warning starts the §1 rotation. The `scan_only` dispatch input is the owner's red button: the whole verdict, nothing ships (night-solid-defense-1). The refresher never blocks the lane: a zero-live catalog warns CALL OWNER and ships nothing of itself. Since night-independent-4 (2026-12-10) the ship credential is the job's `GITHUB_TOKEN` — the `MAINTENANCE_PAT` seat is retired, both rulesets carry an EMPTY bypass list, and the commit job force-pushes the `night-maintenance-weekly` slot branch and then DISPATCHES the Task Ship lane (`pr-ship.yml`, mode `ship`): a GITHUB_TOKEN push fires no push event, so the workflow_dispatch exception (the documented one that does create runs) is the door that gets the unfiltered battery onto the bot's own head. The Task Ship lane opens the pull request, fans the battery out on the slot branch, waits for every workflow run on the branch head to report green, rebase-merges to main (night-independent-4b: the ruleset allows merge and rebase only — squash excluded — so the rebase lands every branch commit byte-for-byte; the ruleset holds the merge to the required `build.sh check-all -q` status check — zero approvals, no bypass actors), and deletes the merged head branch (night-branch-hygiene-1 — the remote branch list mirrors the open review queue). Since night-independent-2 the Task Ship verdict holds one bounded re-run round: a single first red on the branch head is re-run once on the same tree (the measured E2E stresstest legs flake under shared-runner contention), and a red that survives ships nothing — the lane never merges red twice; since night-independent-4b that surviving red also closes its own pull request and deletes the head branch on the dispatched ship path (the queue-hygiene law: green merges, red closes, nothing lingers); since night-independent-10 (2026-12-12) the close reads definitive reds only — a parked `action_required` hold is a wait: the lane posts one comment naming the runbook doors, holds its 75-minute window for the owner's approval click, and the absent owner's tail belongs to the expiry sweep, never this close (the 2026-12-11 incident: pull request #32 closed 27 seconds after the mint on parked runs alone, before the attending owner could click) |
| `pr-expiry.yml` — Dragon Guard - Task PR Expiry | hourly (minute 37 of every hour, UTC) | The review queue's own decay law (night-independent-8, the owner's ask: an unapproved task pull request must not linger an absent month): unapproved `night-*` task pull requests — no approving review, not a draft, not labeled `pr-keep` — older than the expiry window (default 1 day; dispatch input tunes it) close WITH their head branches, the same night-branch-hygiene-1 shape; the keep signals (approve it, convert it to a draft, label it `pr-keep`) are the owner's controls | A refused close reds the lane (fail-loudly: inspect the refusal — usually a ruleset or permission change; the sweep retries next hour); the sweep itself is idempotent and narrated, and the hourly cadence keeps the window honest to within the hour |

Plus the push-time guards (not scheduled, but part of the posture):
`gate-keepers.yml` wholesale on every push and PR, `ci.yml`,
`supermassive.yml`, `supermassive-container.yml`, `audit.yml`,
`miri.yml`, `codeql.yml`, `fuzz.yml`, `proofs.yml` (night-frontier-Z6: the proofs package's per-push for-all and property lanes, capped at 15 minutes wall; since night-frontier-Z12 the for-all tier is a twelve-theorem matrix of one-harness jobs) and `supermassive-verify.yml` (the privileged runtime verification lane, riding every push at its measured 7.2 minutes since night-fly-1 retired its nightly clock; the solver-bound night tier proofs-night.yml retired whole the same day — its single scheduled fire burned 300.6 minutes cancelled with zero solver verdicts — and Z12 made the per-push tier strong enough that no night vehicle is missed), and the three-arm
prebuilt-parity enforcement
(NIGHT-dinner-1 — commit time, publish time, release time). Since
night-cyber-blade-6 the posture also carries the ship lane:
`pr-ship.yml` (Dragon Guard - Task Ship) rides every push to a
`night-*` branch — it opens the pull request for the slot branch
idempotently, polls the real workflow runs on the branch head (never
the PR mergeStateStatus: an org-admin bypass actor reads that state
as CLEAN while CI is still running, and check runs can linger as
ghost placeholders — the zylaxium lessons), rebase-merges only when
the wait loop proves every lane in the floor set green, lands every
branch commit byte-for-byte on main (night-independent-4b: the
ruleset allows merge and rebase only, squash excluded), and
deletes the merged head branch right after (night-branch-hygiene-1).
A red that survives its bounded re-run never lingers on the
dispatched ship path: the pull request closes itself and the head
branch deletes with it (the queue-hygiene law, night-independent-4b
— the zejtron watchdog shape: green merges, red closes). Since
night-independent-10 the red that closes is definitive only
(failure, timed_out, startup_failure): a parked `action_required`
hold is a wait — the lane holds its window for the owner's click
and the expiry sweep owns the absent-owner tail, so an attending
owner is never raced out of their own approval door again.
The floor set names all fourteen push-triggered lanes below, so one
lucky lane never stands in for the battery; a failed run earns
exactly one bounded re-run round on the same head (night-independent-2
— the 2026-12-09 slot pass needed the human equivalent: a manual
re-run plus a dispatch), and a red that survives it fails the merge
hard — the lane never merges a red twice. Since
the owner's unfiltered-CI simplification
(night-dragon-maintenance-2) every push-triggered lane is blind:
any change to anything burns every lane (the former estate-wide
glob spelling's sync tax across seven workflows outgrew the runner
minutes it saved). The deliberate exceptions are the publish lanes
(`release.yml`, `crates-io.yml` — the dedicated `v*` tag trigger,
because a publish is the owner's deliberate act) and the clock
lane (`maintenance.yml` — the AXP1-ZnQ (Architect's eXecution Protocol 1) sentinel watches external
state: the advisory database, the registry, the signing key, and the
repos-for-ci address pool the catalog refresher curates;
the weekly audit/CodeQL/miri clocks retired with the night-fly-1
law, their scans riding every push now).

### Red runs that are not failures (the concurrency supersede)

The Miri and Supermassive lanes occasionally show red on an older commit
after a rapid follow-up push, and the log says it is by design: `miri.yml`,
`supermassive.yml`, and `supermassive-e2e.yml` each run the cosmostrix
stability pattern (`concurrency` keyed on workflow + ref,
`cancel-in-progress: true`), so a newer push to the same ref cancels the
still-running run and the superseded commit reads as failed. The record:
the night-peace-1 push (ae265c6) logged three such reds 14 s after the
night-price-1 push (fc0b018) landed — each killed run's last line is
`##[error]The operation was canceled.`, no test failed, and no
`timeout-minutes` (40–55) was reached at the ~7m50s kill; the identical
code, one docs-only commit later, went fully green on fc0b018 (the same
Miri lane ran 8m42s to `[OK] Miri verification PASSED (121 tests, 0 fail,
439537ms)`). Rerun — or read the newer push's runs — before
investigating.

### The 6.6 family leg's source (the bounded arch leg, night-solid-defense-1)

The 2026-11-21 archive.archlinux.org outage taught the lane two things
in one evening. First the bounded-walk shape (a84a50d): two tight
attempts, then the DNS-vs-host verdict inside ~25 seconds —
`resolver answers + connect dead = host-side outage ... not a code
regression` — where the old shape burned five and a half minutes into
a bare exit 28. Then, when the same single-host outage stayed dead
half a day and reddened run 44948181973 again, the structural lesson:
a single-host source has no business carrying a family leg alone. The
owner's call swapped the leg's source: the 6.6 family now rides
Alpine's linux-lts — the v3.20 branch, whose linux-lts IS 6.6.y
(3.21 and later carry 6.12; edge carries the mainline) — served by
the Fastly-anycast dl-cdn plus three probed official mirrors with the
first answer winning, so no single host can redden the leg again.
The APKv2 container opens with python3's own tarfile (the container
is a plain concatenation of gzip members, the data member last;
proven end to end on the real linux-lts-6.6.142-r0 package), the
modules ride gz-compressed and the stage gunzips them into the layout
the init's insmod chain walks, and the config (`boot/config-<kver>`)
confirms `CONFIG_VIRTIO_NET=m` with `CONFIG_MODULE_SIG_FORCE` off.
The bounded-walk law stays: every fetch carries tight retries, and a
failing mirror names itself in the log. The red-reading guidance from
the outage remains for every leg that still names a single source:
the red is the honest report, the coverage stays whole (the other
four kernel families boot and prove their shards around it).

The first Alpine run (44985065504, commit 6d5b348) closed the row and
named its flake class: the stage leg resolved linux-lts-6.6.142-r0
and both shards booted clean (kernel 6.6.142-0-lts, the `6.6.*`
family witness, the kernel surfaces, and the virtio egress all PASS),
but the fast lane's overhead row read +34.7% — red — while the same
row on the same run's other five kernels sat inside -16.5% .. +13.4%.
The rerun landed +5.5%, green, and the run closed 14/14 (50 checks
green on the commit). The class: Alpine's build is hardened where
Ubuntu and Debian are not — `CONFIG_INIT_ON_ALLOC_DEFAULT_ON=y`
(every allocation zeroed), `CONFIG_HARDENED_USERCOPY=y`,
`CONFIG_DEBUG_LIST=y`, `CONFIG_RANDOMIZE_KSTACK_OFFSET_DEFAULT=y`,
`CONFIG_HZ=300`, read from the shipped `boot/config-6.6.142-0-lts` —
so the 1-vCPU low-spec envelope's overhead ratio carries both an
inflated floor and wide window drift (attempt 1's own sustain row
drifted 16% to 71% across windows). The 30% tripwire stays untouched
for every kernel, and the rerun-before-investigating law is the
response. The class is the ENVELOPE's, not one kernel's: the same
overhead row on the noble 6.8 GA kernel swung -6.9% (run 44985065504)
to +44.7% (run 44988650234, 0 packets dropped) across pushes, and
bookworm's sustain row flaked once the same evening - the 1-vCPU
low-spec envelope shares its core with the runner's co-tenants, so
window throughput drifts by tens of points between runs; a lane that
reds on the depth suite's ratio or drift rows reruns before any
investigation.

## 3. The prebuilt eBPF lane (the one ritual with a hard rule)

After **any** change under `ebpf/`, the same task must also refresh the
lane:

```bash
./scripts/release/refresh-prebuilt.sh   # rebuild + restage + manifest + parity gate
git add ebpf-prebuilt/                  # commit the lane with the sources
```

This is enforced three times (commit hook, wholesale CI gate, publish
job) so the rule here is not load-bearing — the automation catches the
mistake. The doc-level rule survives because the enforcement tells you
*that* something is stale; this procedure is *what to do about it*.
Full contract: [VERIFY_RELEASE.md](VERIFY_RELEASE.md) § keeping the
prebuilt objects fresh.

## 4. Release procedures

**Routine release** (the only path that should ever run): bump the
version in `Cargo.toml`, commit, tag `vX.Y.Z`, push the tag. The
Release workflow builds the four-legged matrix, signs, checksums,
publishes the GitHub Release; the crates.io workflow waits for both CI
lanes on the exact SHA and publishes the registry tarball. The asset
inventory tripwire (NIGHT-dinner-3) fails the release loudly if
`dist/` does not hold exactly 4 tarballs + 12 checksums + (0 or 4)
signatures — an asset-less release can no longer ship green.

**Recovering a broken release** (the incident classes that have
actually happened, with their procedures):

- *Asset-less or wrong-asset release* (beta.3/beta.4 class, see
  [audits/RELEASE_ASSET_REGRESSION_2026-09-27.md](audits/RELEASE_ASSET_REGRESSION_2026-09-27.md)):
  land the workflow fix on `main`, verify CI green, then move the tag
  to the fixed commit (`git tag -f vX.Y.Z <sha> && git push origin vX.Y.Z`).
  The Release workflow re-runs against the fixed YAML and **upserts**:
  same-named assets are replaced, the body regenerates. Precedent: the
  v11.0.0-alpha.1 re-tag. Never delete the release — the upsert keeps
  download URLs stable.
- *Bad crate version on the registry*: `cargo yank --vers X.Y.Z`
  immediately, then fix forward on a new version. crates.io never
  deletes versions and never accepts a re-upload of the same number —
  the yank is the whole remedy.
- *Compromised signing key*: rotate (§1), re-sign the current release
  via the re-tag procedure, and publish the fingerprint change in the
  release notes + the keyservers before anything else.

**After any re-tag**: re-run the full
[VERIFY_RELEASE.md](VERIFY_RELEASE.md) verification battery on the
healed release — checksums, GPG, `zelynic -V`, and `zelynic doctor`
(the `Build:` line must name the flavor and lane of the freshly built
binaries).

## 5. Toolchain and dependency upkeep

- The **eBPF nightly pin** (`EBPF_TOOLCHAIN` in `build.rs`,
  `nightly-2026-09-18` at the time of writing) and the **bpf-linker
  pin** (0.11.1) move deliberately, never on a whim: both are pinned
  because the object build must be reproducible (a forced rebuild on
  2026-09-27 produced byte-identical objects). Moving either is a
  refresh-prebuilt + full-matrix release event, not a maintenance
  commit. The reasoning lives in [STABILITY.md](STABILITY.md).
- `Cargo.lock` moves with every dependency change, `--locked`
  everywhere; `deny.toml` is policy, not documentation — a denied
  advisory needs either a patch or an explicit policy amendment.
- The **weekly dependency sweep walks every committed manifest**
  (night-zen-1): the maintenance lane's refresh step runs
  `cargo update` in every directory that carries a `Cargo.toml`
  (root, `ebpf/`, `fuzz/` today; a new workspace joins the walk
  without touching the workflow), the diff gate accepts any
  repo-relative `Cargo.lock` path, and the commit job stages the
  exact lockfile set the walk produced — the root-only sweep left
  two of the three committed lockfiles out of every weekly refresh.
  night-deps-1: the walk lives in one reusable script,
  `scripts/ci/sweep-cargo-workspaces.sh` — the update step and the
  commit job's staging share it (the two inline copies could drift),
  and it runs locally the same way: default sweeps, `--print-locks`
  lists the staged locks, `--check` is the no-write verdict twin
  that names any lockfile behind its registry.
  The walk can move the `ebpf/` tree, and the prebuilt lane pins
  that tree's blake3, so the sweep carries the **parity rider**:
  the validate job heals the lane through the one writer
  (`refresh-prebuilt.sh`) where the toolchain lives, the healed
  lane rides the artifact to the commit job, and the bot commit
  stages the locks together with the lane that matches them —
  without the rider, the sweep's first `ebpf/Cargo.lock` bump
  (bot commit `40f1859`) left the wholesale gate red on the stale
  pin for a week.
- The pinned light tools that gate the repo locally (shellcheck,
  shfmt, yamllint, codespell, actionlint, ruff) re-pin via
  `scripts/gate-keepers.sh` — the wholesale run prints the pinned
  versions it expects.
- The **CI action pins** heal at commit time — the contract's one
  automatic seat (NIGHT-improve-39's final form, fixup 3): the
  weekly server-side lane (`self-heal.yml`) is retired together
  with its `SELF_HEAL_PAT` push credential, because a standing
  Workflows-write PAT is exactly the secret the owner refused to
  carry. `scripts/gates/check-actions-pins.sh` (NIGHT-improve-40),
  wired through the `.githooks/pre-commit` gate, reads the pins'
  freshness on every commit of a wired clone — advisory by default
  (a remote fact the network may not reach is never a block),
  verdict cached in `.git/zelynic/` keyed on the workflows'
  content with a 6h TTL, classifications MAJOR/MINOR/PATCH in the
  report, strict an opt-in (`git config
  zelynic.actionsHealthCheck strict`), and `auto` the one-step-
  further opt-in (NIGHT-improve-40 fixup 1): a current verdict
  exits with zero output, and a clean-behind verdict re-verifies
  cold (a cached behind is a read, not a write mandate), runs the
  sweep's `--apply` itself under `ZELYNIC_ACTIONS_HEAL_TIMEOUT`
  (default 60s), stages `.github/workflows/` into the index, and
  fails the commit once — review `git diff --cached`, re-commit,
  and the re-commit reads the healed pins as current and stays
  silent; no auto-amend, no push, and every failed or partial
  apply restores the tree from a pre-apply backup before falling
  back to the advisory table (the sweep's `guard_diff` cannot
  arbitrate a pre-commit heal by design — it compares the whole
  tree against HEAD and would flag the contributor's own staged
  work — so the auto path proves the same discipline with
  pre/post snapshots of what actually changed). The heal stays on
  demand and human-carried when wanted:
  `scripts/ci/actions-version-sweep.sh --dry-run`
  prints exactly what a heal would move, `--apply` performs it,
  and the healed pins are committed like any other change (the
  hook re-reads the healed tree; the push rides the contributor's
  own credentials). Since night-cafe-2 the gate carries the same
  heal seat on its own entry point:
  `scripts/gates/check-actions-pins.sh --apply` wraps the sweep's
  apply with the check's preflight honesty (an unreachable API or a
  sub-floor quota is an honest skip, nothing heals) and a fail-closed
  backup/restore shell (a mid-apply death restores the pre-apply
  tree byte-exact), streaming the sweep's report unchanged. What the
  sweep refuses to touch (the
  `@stable` pins, pins ahead of latest, non-version refs) is
  listed in the script's header with the reason for each rule.
  The honest trade: a quiet repository's pins age until the next
  contributor commit — and they age loudly, not silently (a
  scheduled lane goes red on a truly broken pin; GitHub keeps old
  major tags working for years, so age is not rot).
- The **API reads behind the pins** ride the authenticated tier and a
  pinned wire contract (night-dragon-maintenance-X1, 2026-11-02):
  the sweep and the pin health check resolve their reads with the
  machine's own credential (NIGHT-improve-69 — env, gh, or the git
  credential helper; never a new standing secret), and every request
  carries the dated `X-GitHub-Api-Version: 2022-11-28` header, so
  GitHub's default-version drift cannot silently change the response
  shape both tiers parse. The failure class this closes is the one
  the shfmt-resolve incident named: unauthenticated API reads share
  the 60 req/h per-IP pool, a busy pool outlives any 300 s retry
  window, and the retry contract alone cannot clear the failure —
  the Bearer header lifts the cap to the authenticated 1,000 req/h
  and the version header freezes the wire behavior on top.
  Release-asset downloads stay bare on purpose: they redirect onto
  the release CDN and a forwarded Authorization header can taint
  the signed asset URL.

## 6. Docs hygiene

The [README index](README.md) is the map; keeping it honest is cheap
and pays every long-break return. When a doc changes purpose or a new
doc lands, the index gets the same commit. Since the
NIGHT-total-lts-8 followup that law is machine-enforced: gate 20 of
the battery (`scripts/gates/check-audits-index.sh`) fails any push
whose tracked `docs/audits/*.md` docs carry no index row, so the
institutional-memory map cannot drift behind the records again. Since
night-audit-3 the same recipe covers the map's living tree too: a
tracked `docs/*.md`, `docs/archive/*.md`, `docs/research/*.md`, or
`docs/research-future/*.md` doc without a canonical index row fails
the push the same way (the ungated halves had drifted — the
quota-saver physics page and the v20-era archive had no rows). The
[CLAIMS_VERIFICATION.md](CLAIMS_VERIFICATION.md) ledger is the deeper
discipline: any *claim* (a number, a "fastest", a "zero") that appears
in public-facing text must have a verifying mechanism recorded there —
a claim without a ledger entry is a bug in the docs.

## 7. Workspace hygiene

Three incident classes that live in the workspace rather than the
source — each recorded here with its fix so the next maintainer
recognizes them on sight instead of rediscovering them.

### The root-owned `__pycache__` class (fixed, night-dragon-maintenance-T1)

The python harnesses under `scripts/` (depth, supermassive, bench)
are documented to run under `sudo` — their eBPF work needs the
privilege. CPython caches the bytecode of every IMPORTED module
beside its source, so running any harness wrote
`__pycache__/*.pyc` files under `scripts/lib/` (the shared
`zelynic_harness_lib` is the imported module; an entry script itself
runs as `__main__` and is never cached). When the interpreter ran as
root, those cache files carried root ownership — and the later,
perfectly normal non-root cleanup of the tree died with
`Permission denied` on each `.pyc` (the 2026-10-28 field report:
`rm -rfv zelynic` blocked on
`scripts/__pycache__/zelynic_harness_lib.cpython-314.pyc` and two
siblings). The files were never tracked — `.gitignore` carries
`__pycache__/` and `*.pyc` — the damage was purely local, which is
exactly why it sat unnoticed until a teardown hit it.

The shipped fix removes the phenomenon instead of documenting
around it: every python entry point under `scripts/` now sets
`sys.dont_write_bytecode = True` immediately BEFORE its first local
import (the guard block sits directly above the
`import zelynic_harness_lib` line in all fourteen harness entry
points that import repo-local code — the depth, supermassive, and
bench suites; entry scripts that import nothing repo-local need no
guard), so no repo-local bytecode is written at any privilege level.
The cost is a per-run recompile of the shared lib — milliseconds for
test harnesses, invisible next to the eBPF work they drive. The rule
going forward: a new harness copies the guard block; a python file
under `scripts/` that imports repo-local code without the guard is a
regression of this class. A checkout already poisoned by pre-fix
root-owned caches recovers with one sudo cleanup:
`sudo find . -name __pycache__ -type d -prune -exec rm -rf {} +` —
after that the tree is normal-user-owned again and the guard keeps
it that way.

night-cafe-1 added the shell-layer second wall: the shared shell
library and the root-lane drivers (`scripts/lib/harness_lib.sh`,
`scripts/ci/supermassive-init.sh`, `scripts/ci/e2e-init.sh`,
`scripts/labs-exp/verify-cli-ux.sh`) export
`PYTHONDONTWRITEBYTECODE=1` before any interpreter they spawn, so a
future unguarded entry point or an inline `python3 -c` import stays
harmless on every non-sudo lane. The export does not survive sudo's
env_reset — that is why the per-file guard blocks remain the
authoritative root-lane wall rather than a redundant belt.

### The unknown commit id class (armed since NIGHT-ask-1)

A binary that cannot name its commit prints `unknown` in the
version report's `Build:` line — the incident class a sibling
project hit on its registry-installed binary (`Build: linux-amd64-gnu
(unknown)`). zelynic is armed against it: build.rs's commit-sha
chain (git -> `GITHUB_SHA` -> the registry tarball's
`.cargo_vcs_info.json`, NIGHT-ask-1 with the NIGHT-improve-44
normalizer) recovers the exact short sha on a `cargo install`
build, so the registry lane reports the commit it was packed from,
never `unknown` (VERIFY_RELEASE.md §4, "Verifying a crates.io
install"). The chain degrades to `unknown` only when every lane
fails, and the realistic causes are all publish-time: the crate was
packed outside a git checkout (cargo then writes no vcs document at
all), or the document carries no usable sha. The rule that keeps the
lane honest permanently: publish only from a clean git checkout of
the tagged commit — the `crates-io.yml` workflow does, and the
manual procedure in VERIFY_RELEASE.md does — never `cargo publish`
from a plain source export, and never from a tree whose HEAD is not
the tagged commit.

### The in-tree artifact staging class (armed, night-zen-1)

The field report is the sister project's, not this tree's
(2026-11-12, the zejtron bot commit `9708883`): the weekly
maintenance lane's commit job downloaded its validated lockfile
artifact into an IN-TREE staging directory (`.auto-update/`), and
the `git add ':(glob)**/Cargo.lock'` sweep matched the staged
copies too — the bot commit landed three lockfiles at their
staging paths (`.auto-update/Cargo.lock`,
`.auto-update/ebpf/Cargo.lock`, `.auto-update/fuzz/Cargo.lock`) on
top of the real ones, a 724-line diff of pure staging debris
riding an otherwise-valid dependency sweep. The guard never saw it
coming: `git diff --name-only` reads tracked paths only, and
untracked staging files are invisible to it — the glob was the
only thing that could reach them, and the glob reached everything.

zelynic arms against the class where zejtron patched it, at the
same three layers:

1. the artifact lands OUTSIDE the work tree
   (`${{ runner.temp }}/validated-dependency-lane`), so no staging copy
   can ever exist at a tracked path;
2. the commit job stages the EXACT lockfile set derived from the
   manifest walk (each `Cargo.toml` path rewritten to its sibling
   `Cargo.lock`) — never a glob, so nothing outside the walked set
   can match;
3. `.gitignore` ignores `.auto-update/`, so even a future edit
   that moves the download back in-tree cannot track the staging
   tree.

The recovery for a checkout already carrying the leak is one
command:

```
git rm -rq .auto-update
```

The rule going forward: a workflow that downloads an artifact
before committing lands it under `RUNNER_TEMP`, never in-tree; and
a `git add` in a bot lane stages an explicit path list, never a
glob.

## 8. Field-evidence harvesting (the standing sensor)

The owner's daily use is the one instrument the sandbox cannot
fabricate: a KVM leg has no opinion about a real browser session's
histogram drift, and a witnessed bypass miss is by definition
unscripted. The full ritual — the watch table, the five-field
entry format, the graduation rule — lives in
[FIELD_EVIDENCE.md](FIELD_EVIDENCE.md); this seat records only the
trigger discipline:

- **An anomaly in daily use** (a verdict band that reads oddly, a
  counter disagreeing with the wire, a session the surfaces cannot
  explain, a teardown that fails) → one entry in the log, the same
  day, five fields. The expensive part of evidence is writing it
  down late or never.
- **A workload class change** (a new heavy app becomes routine,
  the link changes, a sync client joins the machine) → one
  `scripts/bench/quota-saver-ab.sh` run (the wire shape of the
  class) and one `scripts/bench/ee-resource-bench.sh` run (the
  monitor's own cost on the new load). Both refuse loudly when a
  prerequisite is missing and clean up after themselves.
- **Never on a clock.** The two deferred items the sensor serves
  (the emit-on-change histogram, the bypass three-way) reopen on
  evidence, and evidence piles only if it is booked.

The precedent that prices the ritual: the 2026-11-09 live readings
retired two bookings (36.8x and ~25x over) after every automated
instrument had blessed them — daily use is the retirement door no
harness replaces (the booking law,
[CLAIMS_VERIFICATION.md](CLAIMS_VERIFICATION.md)).

## 9. Cadence summary

| Every | Do |
|-------|----|
| push | nothing manual — the gate battery runs itself |
| when daily use surprises | one [FIELD_EVIDENCE.md](FIELD_EVIDENCE.md) entry, the same day (§8) |
| when a workload class changes | one `quota-saver-ab.sh` + one `ee-resource-bench.sh` run; a surprising figure is itself an entry (§8) |
| weekly (Sun) | read the AXP1-ZnQ (Architect's eXecution Protocol 1) sentinel verdict (`maintenance.yml`) + the CodeQL and security-audit results; rotate the GPG subkey if the 30-day warning fired |
| monthly | skim `git log -- docs/` for purpose drift; re-run `./scripts/gate-keepers.sh` once on the dev machine (re-arms the commit hook if the clone moved) |
| per release | the §4 routine; the §3 ritual whenever `ebpf/` moved in the cycle |
| quarterly | full sandbox validation matrix ([SANDBOX.md](SANDBOX.md)), a fresh dated audit doc recording the state of the project, and a stale-secret review (§1) |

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
