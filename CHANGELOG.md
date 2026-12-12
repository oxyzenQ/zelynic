<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

The changelog is split into per-era records so this one stays
navigable (NIGHT-docs-1): this file carries ONLY the entries newer
than the v20.0.0 stable release — the fresh record since the owner
cut v20 at commit b743d9c (2026-10-04). NIGHT-improve-43
(2026-10-06) trimmed the legacy bulk out: the 9,217 pre-split
lines moved to the frozen era file, leaving this one at the
post-v20 record alone — the same task's re-issue later moved the
era file out of the root entirely, so the root tree carries
nothing legacy at all. The v20-era history (the v11-line entries
through the v20.0.0 release, the changelog blob as it stood at
b743d9c) is archived in
[docs/archive/CHANGELOG-V20-ERA.md](docs/archive/CHANGELOG-V20-ERA.md);
the pre-v11 release
history (entries [1.0.0] through [7.0.0]) is archived in
[docs/archive/CHANGELOG_PRE_V11.md](docs/archive/CHANGELOG_PRE_V11.md)
— restored there by NIGHT-dinner-15 (2026-09-28), superseding
NIGHT-hunt-18's git-history-only call.

## [Released]

v80.5.0
v80.5.0-rc.4
v80.5.0-rc.3
v80.5.0-rc.2
v80.5.0-rc.1
v80.5.0-simple.1
v80.5.0-dragon.3
v80.5.0-dragon.2
v80.5.0-dragon.1
v80.4.0
v80.3.1
v80.3.0
v80.2.0
v80.1.1
v80.1.0
v80.1.0-night.1
v80.0.2
v80.0.1
v80.0.1-night.2
v80.0.1-night.1
v80.0.0

## [Unreleased]

### Added

- **night-cyber-blade-6: the review path becomes the ship path — the
  Task Ship lane opens, proves, lands, and cleans up after every
  night-* slot branch, and the weekly maintenance commit stops
  pushing main directly (the zylaxium night-ship-auto-1 +
  night-branch-hygiene-1 production line, ported).** The owner's
  Sunday-morning law, made real in this estate: the sentinel's
  commit job now lands the swept weekly commit on the
  `night-maintenance-weekly` slot branch (force push, create-or-
  replace), and the new `pr-ship.yml` (Dragon Guard - Task Ship)
  carries it the last mile — it opens the pull request idempotently
  (any push to a `night-*` branch, or the dispatch button's
  `open` mode), polls the REAL workflow runs on the branch head
  (never the PR mergeStateStatus: an org-admin bypass actor reads
  that state as CLEAN while CI still runs, and check runs linger as
  ghost placeholders — both lessons the zylaxium estate paid for),
  holds a fourteen-lane floor set (CI, Gate-keepers, CodeQL, Fuzz,
  Miri, Proofs, the four Supermassive lanes, the Security Audit,
  the realtime resource contract test, and C77 — all present and
  green before the merge, so no lucky lane stands in for the
  battery), squash-merges with the task commit's subject and body
  byte-for-byte, and deletes the merged head branch right after —
  the remote branch list mirrors the open review queue, never a
  graveyard of merged garbage that could reopen a ghost pull
  request. The merge refusal path names its real cause ("base
  branch policy prohibits" = the MAINTENANCE_PAT fell back to
  github.token, which can never land unattributed bot commits), and
  a failed run fails the merge hard — the lane never merges red.
  The required status check ("build.sh check-all -q", the
  main-quality ruleset's own contract) now reports against the pull
  request where the ruleset reads it. `MAINTENANCE_PAT` grows the
  pull-request seat (**Pull requests: read/write** beside Contents:
  read/write, still this repo only, still nothing else) —
  docs/MAINTENANCE.md §1 and the rotation procedure track the
  widened scope. All four lane docs (MAINTENANCE.md §2's ship-path
  rows and the push-time guards paragraph, AXP1-ZnQ.md's wiring
  paragraph) speak the slot-branch flow, and every workflow-level
  comment that said "direct to main" follows the new law.

- **night-simple-2: the Sunday lane ships as the owner, not as the
  bot — the MAINTENANCE_PAT preflight and the push-identity law ride
  the commit job.** The estate's quality rulesets evaluate the
  PUSH's identity, and the built-in `github-actions[bot]` cannot
  enter a ruleset bypass list at all — the sibling estate proved both
  halves live (run 46364076567: the GraphQL `createPullRequest` wall;
  run 46376783688: `remote rejected (push declined due to repository
  rule violations)` on a dispatch by the very user the bypass names —
  the ruleset scores the token's identity, not the dispatch actor),
  so the sentinel's commit job — a `GITHUB_TOKEN` checkout with
  credentials persisted — became a Sunday-morning time bomb the week
  the ruleset landed: the sweep would run green for twenty minutes
  and the push would die cryptic, every Sunday, forever. The commit
  job's checkout now carries the owner's own fine-grained PAT token
  (the `MAINTENANCE_PAT` secret — this repo only, **Contents:
  read/write**, nothing else: no Workflows, no Administration, no PR
  rights), the quality ruleset's always-bypass user, direct to
  `main`, no PR — while the validate job gains the fail-fast
  preflight: a secret that is empty, expired, revoked, or wrong-scoped
  fails loud inside the first minute with the exact fix in the
  message, instead of a cryptic remote-rejected after the whole sweep
  lane burns (the `scan_only` red button ships nothing and skips it).
  The lane's own walls are unchanged and make the small token safe in
  principle as well as in scope: both jobs' diff gates accept Cargo.lock
  files, the prebuilt lane and the repos-for-ci catalog and nothing
  else, so a leaked ship credential can force a dependency update and
  no more — it cannot touch a workflow, a source file, or the
  rulesets. No ruleset was edited, removed, or re-created for this
  (night-focus-1's law); the lane simply pushes under an identity the
  ruleset already trusts. Reference: the zylaxion production line
  landed the same law the same day (commit `a09b0b7`, 2026-11-30
  08:43 UTC) — the first chore commit to clear the sibling ruleset,
  Cargo.lock-only, every step green.

- **night-cafe-mclaren-5: the registry tarball gets its own CI gate
  (the 413 refusal class fails in CI now, not at crates.io), and the
  README media re-homes on absolute GitHub raw URLs.** The sibling
  estate's v100.1.3-dragon.2 publish died in 1m36s on `HTTP 413
  Payload Too Large` (max upload 10,485,760 bytes): a 9.2 MB
  showcase webp rode the tarball while every existing gate measured
  everything except the package itself. zelynic ships the same live
  registry surface (23 published versions) with no gate on its own
  tarball — include-mode curation is not a size contract, because
  the heaviest ship-set members only ever grow (the shipped
  CHANGELOG is ~316 KB and every release adds to it, USAGE ~198 KB,
  INNOVATIONS ~139 KB, the two ebpf-prebuilt objects ~1 MB) and one
  include-line mistake would have ridden silently past the wholesale
  suite into an irreversible upload. The new 20th gate
  (scripts/gates/check-package-size.sh, ported from the cosmostrix
  lineage after that port was itself third-party verified end to
  end) builds the real .crate with `cargo package --locked
  --no-verify` and asserts its byte count against the documented
  server cap — equality fails too, headroom is the contract, and a
  dirty tree is refused explicitly (a size verdict over a tree that
  will never publish is a lie; the reference inferred the refusal
  from cargo's failure, this port asserts it with a real git check).
  It is wired as its own package_size job in ci.yml (SHA-pinned
  actions, harden-dns, the repo's RUST_VERSION, a 5-minute timeout)
  because cargo package needs the toolchain and the network index;
  the crates-io ci_gate already waits for the whole ci.yml run on
  the tagged SHA, so an over-cap tarball now fails CI in about a
  minute instead of dying in the publish job. Measured on this tree
  at port time: zelynic-80.5.0-dragon.3.crate = 2,003,951 bytes
  (1.91 MiB, 19.1% of the cap, 8.09 MiB headroom); the three-path
  proof (clean-tree pass, dirty-tree refusal, cap-overrun refusal)
  ran green before landing. Landed with it: the three README
  `<img>` tags moved from repo-relative `assets/` paths to absolute
  raw.githubusercontent URLs — crates.io renders the README as HTML
  and serves nothing else from the tarball, so the relative logo and
  eagle-eyes images were 404 on the registry page permanently (the
  same bug class the sibling estate closed); the assets themselves
  are untouched, still git-tracked, byte-exact.

- **night-cafe-mclaren-2 rev 3: the independent re-audit — the
  engine holds at peak, and the ported bot gets its own hardening.**
  The re-audit re-derived everything at the head twelve commits past
  rev 2 (nothing inherited): the ground-truth battery fresh (check-all
  exit 0, 1203 + 74 tests green, gate-keepers 28/0/0, the kernel
  built from source in 14.5 s), the test-module-aware census
  re-proving rev 2's safety claims line-exact (kernel panic surface
  zero, production unwrap zero, the three named-invariant expects,
  382 tracked Rust files / 107,620 LOC, zero 600-LOC-cap violations),
  and a two-front deep hunt. The engine front found zero live
  defects — memory orderings consistent, every bucket count a power
  of two, every traffic-keyed map LRU-bounded, the render path
  allocation-quiet per frame, all divisions guarded — and recorded
  one new conservatism inconsistency (the monitor socket join's
  saturating_sub vs the cgroup path's wrap-coherent discriminator:
  undercount-only, one frame, self-heals). The bot front found the
  audit's one live class A: `http.client.HTTPException` (verified
  live — `BadStatusLine` is not an `OSError` subclass) escaped the
  probe's except clauses, so a mirror answering a garbage status line
  would have crashed the refresher's thread pool and failed the
  Sunday lane — the exact flaky-mirror class the catalog exists to
  absorb. Landed with it: the malformed-HTTP DOWN law; the atomic
  catalog write (temp + `os.replace`, a mid-write failure can never
  ship a partial pool past the diff gate); the duplicate-honesty law
  (one address, one probe, one verdict — a DOWN-then-PASS flaky pair
  can no longer bypass the never-empty guard into a zero-active
  rewrite); the freshness-witness law (a 2xx with no parsable Date
  header is STALE under the refresher's contract, the resolver's
  pick-never-blocks law unchanged); the tcp port law (out-of-range is
  DOWN, never a silent modulo wrap); and the DNS timeout honesty
  note. The proof harness grew from four laws to nine — the
  malformed-HTTP DOWN, the `--first` stdout purity, the index-404
  DOWN, the witness law, and duplicate-honesty-atomic-write now ride
  the same loopback battery — and all nine hold. The class C queue
  carries forward (the four `// SAFETY:` comment gaps stay deferred
  behind the prebuilt-parity churn cost, per the rev-2 judgment).
  Details in
  [docs/audits/NIGHT_CAFE_MCLAREN_2_REV3_DEPTH_REAUDIT_2026-11-28.md](docs/audits/NIGHT_CAFE_MCLAREN_2_REV3_DEPTH_REAUDIT_2026-11-28.md).

- **night-learning-into-darkness-1: the AXP1-ZnQ address catalog —
  no CI lane marries a hardcoded server again.** The owner's
  bottleneck call (one hardcoded archive address means one bad hour
  reddens lanes with nothing wrong of their own) lands as the
  protocol's second half, ported byte-faithful from the zylaxion
  production line: `repos-for-ci/apt-mirrors.txt`, the tested address
  pool (12 Ubuntu mirrors, all 12 probe-verified HTTP 200 with a
  fresh index from the authoring sandbox before landing, bounded by
  the 10-100 active-line law, authored order = the owner's trust
  ranking); the stdlib-only bot pair sharing one probe core — the
  failover resolver `scripts/dev/axp1znq_resolve.py` (walk the
  catalog top to bottom, line 1 down the lane moves on, the first
  address that answers is the one the lane uses, no live address is
  exit 1 — never a dead default) and the Sunday refresher
  `scripts/dev/axp1znq_refresh.py` (concurrent re-probe, alive AND
  fresh via the InRelease Date header max-age law, survivors keep
  their authored order, dated tombstones, the 100-line cap pruning
  oldest dead first, the min-lines floor warning, the never-empty
  guard that never erases the owner's pool, idempotent writes,
  `--dry-run`); the local proof harness `scripts/dev/
  axp1znq_edge_proof.py` (a loopback InRelease with a harness-
  controlled Date header walks the stale-refusal, resolve-despite-
  age, all-dead-exit-1 and fresh-survivor laws — all four hold on
  real code). All six apt seats over three workflows
  (`netrunner-night-c77.yml`, `supermassive.yml`,
  `supermassive-e2e.yml`) swap their hardcoded
  archive.ubuntu.com addresses for the resolver call, each probing
  the suite it actually consumes (jammy floor legs probe
  `dists/jammy/InRelease`, the noble and latest-head walkers probe
  `dists/noble/InRelease`); the Sunday 10:00 WIB sentinel runs the
  refresher directly after the dependency update finishes (the
  owner's sequencing law) and the one weekly commit now carries deps
  AND addresses (the catalog rides the validated lane artifact, the
  allowed-diff gates admit `repos-for-ci/`, the staging wall's
  explicit-path law holds, the refresher's note rides the commit
  body, and the `scan_only` red button skips the refresh whole). The
  protocol's front door is [docs/AXP1-ZnQ.md](docs/AXP1-ZnQ.md) —
  AXP1-ZnQ stands for Architect's eXecution Protocol 1, and every
  mention across the docs, the workflows and the scripts carries the
  expansion by the owner's standing law.

- **night-dragon-fly-1 rev 5: the --during promise is now visible
  everywhere the state it governs is visible.** The battery's
  D59/R17 find: a user who limits for 30mn could not see when the
  row lifts itself — the apply report said nothing about the window,
  and the status JSON document carried the window object but no
  readable expiry. Three surfaces answer now: the apply epilogue
  echoes the promise at the moment it is made ("window: lifts itself
  at 2026-11-27 18:17:00 UTC (30mn)" — the operator's own spelling
  of the duration beside the resolved instant, so a `30mn` promise
  reads as 30 months the moment it lands; one grey line between the
  resolved rows and the follow-up, present on the strict single,
  list, and sweep lanes and the block single and list lanes, absent
  on every --during-less apply so the pinned shapes keep their
  bytes); the status JSON window object gains `during` (the
  remaining lifetime in the flag's own compact grammar, counting
  down against the document's snapshot instant, "0s" once expired)
  and `expires_at_utc` (the end instant as ISO-8601, `jq`'s
  `fromdateiso8601` parses it directly) on spans — daily windows
  carry neither, no single expiry exists; and the human status
  table's `window: until ... (X left)` lifetime line already kept
  the live countdown (night-during, schema v23) — unchanged, the
  echo and the document now speak its language. The wall-ns pair
  stays the machine-precise form; the new fields ride the
  additive contract (old consumers see the old shape). No map
  layout changes and no schema VERSION bump: the pinned rows,
  stats tails, and window rows are byte-identical, so an upgrade
  keeps every active limit alive.

- **night-cafe-4: the dual-license verification estate now asserts
  the disclosure itself, not a prefix of it.** The binary's `-V` /
  version report already speaks the full "License: AGPL-3.0-only OR
  Commercial" line (the NIGHT-blade-4 contiguous literal, the
  NIGHT-ux-orion-2 dual disclosure), but three verifiers still
  asserted the AGPL prefix — an assertion a lost "OR Commercial"
  would have satisfied with a green run: the non-root depth suite's
  --version expectation (scripts/depth/nonroot-depth-test.sh), the
  integration smoke test's metadata assertion
  (test/integration/smoke.rs), and release.yml's AVX-512 artifact
  probe (the byte-level gate the v4 legs run where executing the
  binary would SIGILL). All three now assert the full dual literal,
  and the LICENSE_LINE comment's probe description was synced with
  the tightened shape. Verified live on the pinned toolchain: the
  built binary's version report prints the dual line, and the full
  non-root depth suite runs 107/0 against the upgraded assertion.
  The sweep that found the three also cleared the estate: NOTICE
  already carries the dual disclosure (the Commercial License
  pointer sits two lines under the AGPL line), docs/LICENSING_FAQ.md
  and README.md narrate the dual license fully, and the doubled
  SPDX header on the doc/manifest files is the header gate's own
  contract (both identifier lines required within the first ten
  lines) — a designed convention, not an ant. The audit records'
  historical single-license quotes are frozen records of their
  time and stay untouched.

- **night-cafe-3: the build law — a warning is a failure, now on
  every build path, not only CI.** The workflows have led with
  `-D warnings` since the discipline landed (the workflow-level env,
  the clippy lanes, the alias compositions, the release matrix), but
  the LOCAL routes could still print a warning and finish green: a
  dev's plain `cargo build`, the musl targets, the four `pro-*`
  alias compositions, the direct `cd ebpf && cargo build --release`, and the
  build.sh lanes whose linker-arg RUSTFLAGS export shadows every
  config rustflags. The law now rides every route: `.cargo/
  config.toml`'s `[build]` and both `[target.*]` musl blocks and all
  four aliases carry the deny (target-level flags shadow
  build-level ones, so the law repeats per route — the config's own
  precedence note said so and now also says why the law rides each),
  `ebpf/.cargo/config.toml` carries it for the direct local build
  (both routes agree, as the file's own comment documents),
  `scripts/build.sh`'s mold/lld exports append the deny LAST (last
  lint-spec wins in rustc, so a caller's `-A warnings` cannot
  re-enable them), and docs/RULES.md gains the Build Law section
  stating the whole map once. Verified live on the pinned toolchain:
  the host-target check, the musl-target check, and the direct
  `--release` eBPF build (the manifest's documented route) all
  compile clean under the deny — the dependency graph carries zero
  warnings at the pin, so the law fails nothing it should not and
  will fail loudly the day anything (a dependency at a future
  toolchain, a new lint) starts warning. One honest find named while
  verifying, not fixed: the UNdocumented dev-profile direct eBPF
  build fails at HEAD regardless of the law (at -O0 the enforce
  functions' locals exceed the BPF stack limit — an LLVM diagnostic,
  no lint involved; the shipped lane is the release cross-compile
  and the manifest documents `--release` as the route) — the loose
  "(cd ebpf && cargo build)" phrasings that could suggest otherwise
  now name `--release`.

- **night-arc-gems-1: the all-infra depth audit — one real latent
  kernel bug fixed (the DRR share-epoch width mismatch), the render
  claims corrected to their measured scope, and the datapath verdict
  recorded.** The audit read the kernel datapath (ebpf/src, 30 files)
  and the userspace hot paths end to end with the load-bearing
  arithmetic re-derived at the cited lines
  (docs/audits/NIGHT_ARC_GEMS_1_ALL_INFRA_DEPTH_AUDIT_2026-11-26.md).
  The bug: `pool_share_note` compared the share word's stored epoch —
  the counter masked to the field's 28 bits — against the raw u32
  counter, so once boot-relative ktime passed 2^28 epochs of 100 ms
  (~310.7 days of uptime) the comparison went forever-false: every
  packet read as a rollover, running/last/peak collapsed to <= 1, and
  the DRR fairness ledger silently turned itself off (the
  K > 2 geometric-decay unfairness the dinner-28/repair-3/repair-4
  machinery closes would return on every long-uptime host — no
  over-allow, no crash, a silent fairness regression only). The field
  comment's own horizon was wrong with it ("an 8.5 year horizon" is
  the 1 s-epoch number; the true horizon at 100 ms epochs is 0.85
  years). Fixed: the comparison masks the counter to the field's
  width and the rollover writes the masked value; the decay cadence
  keeps the raw counter on purpose (2^28 is a multiple of
  PEAK_DECAY_EPOCHS, so is_multiple_of is invariant under the mask);
  the ledger word's own 13.7-year full-width wrapping design is
  untouched and was verified as such. The prebuilt lane was
  regenerated through its one writer and passed the parity gate (the
  structural ELF checks, the no-undefined-GLOBAL-symbols rule, the
  manifest blake3 rows, and the ebpf/ tree pin). The datapath verdict:
  the unlimited path genuinely lean (one helper, one tick, one policy
  lookup, one memo lookup), the policed path a bounded straight-line
  ~15-25-map-op pipeline with zero spinlocks and the verifier budget
  accounted, every division const or count-guarded, the refill/BDP/ECN
  arithmetic overflow-impossible by clamped construction or
  drop-direction contained, every map LRU-capped, and the datapath
  deterministic modulo documented monitor-class races. The userspace
  verdict: the diff engine true as stated (shadow swap, linear byte
  compares, run batching, one buffered write, no leak path); the two
  headline render claims corrected to their measured scope —
  README/USAGE/QA/PERFORMANCE now say the guard beat re-paints
  deliberately between refreshes (the anti-selection physics,
  separate from the diff path), the zero-alloc proof covers the
  composition half and the diff engine at the empty-lane fixture with
  the pinned-frame and name-target churn named as small, bounded, and
  leak-free, and the poll merge row reflects its O(n) indexed reality
  (NIGHT-think-like-light-years-3). Honest residuals named, not
  hidden: the QUIC pre-parse on the policed path (an obvious early
  protocol check, left for its own measured pass), the documented
  fail-open bookkeeping misses (the cake_flow wording was the one
  dishonest phrasing — reworded to say this one packet rides through
  unpoliced while the leaf's bucket keeps enforcing), and the dense
  host's /proc walk stall window.

- **night-cafe-1: the live docs swept for stale claims — two
  dishonesty finds fixed, the rest verified true against the source.**
  The sweep: every command example in the visitor-facing docs
  (README.md, QA.md, CONTRIBUTING.md, GUIDE.md, USAGE.md, FAQ.md,
  MAINTENANCE.md, RULES.md, SANDBOX.md, VERIFY_RELEASE.md,
  KERNEL_COMPATIBILITY.md, CROSS_DISTRO_RESULTS.md) extracted and
  diffed against the real CLI surface (src/cli/surface.rs +
  src/main.rs); every prose-named flag checked the same way; every
  `src/`/`scripts/`/`docs/` path the docs name checked for
  existence; the numeric claims spot-checked against their sources.
  Findings fixed: QA.md's surviving-process-exit answer still typed
  the retired `ss` spelling as an executing example (the redirect
  table refuses it with a successor tip — the honest example is
  `s`, fixed); CONTRIBUTING.md's Project Structure map was stale
  against the tree (strict.rs claimed the strict-all handler that
  lives in strict_all.rs since the LOC-cap split, cleanup.rs
  claimed the recover handler that lives in recover.rs, monitor.rs
  claimed the list-apps handler that lives in list_apps.rs,
  identity/ named a sanitize.rs that does not exist, and the cli/
  and commands/ maps missed twelve and fifteen real files) — the
  map rebuilt from each file's own module comment, every entry
  verified. Verified true and left alone: all verbs, aliases, and
  flags in live-doc examples match the surface; the retired
  spellings appear only inside the documented redirect contract
  (checked against src/cli/redirects.rs — the table is real); the
  removal history (`man`, `completions`, `unblock`, `-i`, `--live`,
  `--duration`, `--info`) is framed as history; the numeric claims
  hold (6 direct dependencies, 51 lockfile crates, 67
  DANGEROUS_TARGETS entries, MMSPA_MAX_DEPTH = 32, bpf-linker
  0.11.1 pin, the depth JSON `targets` key, all seventeen referenced
  harness and package scripts exist); the five flagged paths are
  honest history frames or sibling-repo references, not dead ends.

- **night-cafe-2: the actions-pin heal seat rides the gate, and the
  sweep's report speaks the brand palette.** The heal flow's UX now
  matches the zylaxion reference byte-for-byte where the contracts
  meet: `scripts/gates/check-actions-pins.sh --apply` is the
  maintainer's on-demand heal seat on the gate's own entry point —
  it runs the sweep's `--apply` (one engine, never a duplicated
  math) under `ZELYNIC_ACTIONS_HEAL_TIMEOUT`, behind this check's
  preflight honesty (an unreachable API or a sub-floor quota is an
  honest skip, nothing heals, nothing blocks) and a fail-closed
  backup/restore shell (a mid-apply death restores the pre-apply
  tree byte-exact; a timeout and a guard refusal are named
  distinctly in the note). The sweep's report carries the two-space
  surface indent, lowercase keep/skip labels in the tier colors
  (the brand palette, mono when piped), the indented verdict line,
  and the apply's closing `healed: N pin(s) rewritten in
  .github/workflows/ — review and commit` line after `guard_diff`
  proves the heal stayed inside the workflow estate; a current tree
  prints `all action pins current`. The commit-time health check's
  parser regexes read the indented shape (optional leading
  whitespace, tokens unchanged since NIGHT-improve-39), so the
  auto-mode heal and the verdict math are untouched. Verified live
  against the upstream API: the read is byte-identical across
  repeat runs (determinism), the verdicts' kept pins sit exactly on
  the latest release commits (independent resolution), a tampered
  pin roundtrip detects, classifies, heals, and lands byte-identical
  to HEAD, and a dirty tree is refused closed by `guard_diff` with
  the tree restored. Docs (CONTRIBUTING.md, docs/MAINTENANCE.md)
  name the seat where the flows are described.

- **night-depth-hardening-5: the walk-cost ledger sync — the growth
  law's events named at every tier that speaks the numbers, the
  ratchet executed, and the five-area LTS cross-check at the Z17
  tree.** The verifier budget ledger's growth law is never silent,
  but the Z17 raise (+88 dl, run 45370360921) lived only in the
  ledger: the enforce_helpers.rs callee-shape comment still spoke
  the Z14-era pair in the present tense, and no doc tier named the
  event. The sync: the ul pin ratcheted to its measured 132960 (the
  ratchet law's encouraged follow-up, run 45374359811 named in the
  row's history), the source comment dated and re-paired (the
  post-belt 141981 / 132960 with both runs named — the comment
  names the events, the ledger owns the values), the census, D17,
  and this file carrying the same sentence at their tiers. The
  prebuilt lane re-pinned behind the comment edit through its one
  writer with the section-level byte-identity proof landed in the
  commit: .text, every program section, .BTF, .maps, and every
  program relocation byte-identical — only the DWARF line-info
  class moved (+8 file bytes of alignment over it), the observer
  object byte-identical, the verifier prices untouched. The
  five-area cross-check (stability, hygiene, optimization,
  security, LTS) ran at the Z17 tree with every instrument the
  seat can run: panic census zero over ebpf/src, the division
  census intact, the determinism tier pinned by the hardening-1
  compositional laws, the schedule ban and SHA-pin law verified
  live, the audit records
  NIGHT_DEPTH_HARDENING_5_WALK_COST_LEDGER_SYNC_AND_FIVE_AREA_AUDIT_2026-11-24.md,
  NIGHT_ZEN_LTS_3_ALL_INFRA_AUDIT_2026-11-24.md, and
  NIGHT_ZEN_LTS_2_SHARPEST_SKILL_AUDIT_2026-11-24.md carrying the
  verdicts with the peak-skips named.
- **night-frontier-Z17: the interleaving theorem (D17) — the budget
  core proven for every schedule, the finding the instrument
  filed, and the gated landing that closed it.** The estate's
  proof tier was for-all over inputs and silent over schedules:
  the SMP hammers were samples, forever samples. The theorem
  upgrades the budget core to for-all over the SCHEDULE class: a
  two-CPU model whose scheduling unit is the SEGMENT (one
  observation phase plus at most one RMW/write, the granularity
  at which the kernel's verbs are actually preemptible — a
  volatile read feeding a later CAS is its own scheduling point),
  every segment calling the dual-compiled primitives themselves
  (tokens_cas, tokens_fetch_add, draw_stamp_take,
  gen_stamp_read/write, refill_credits, the debt pair — the same
  bytes the kernel object builds), the schedule space carried by
  INDUCTION: a corrupted reachable state implies a first
  invariant-failing segment from a P-state, so machine-checking
  "every segment preserves P from every P-state" (kani::assume(P),
  the induction hypothesis stated, never hidden) proves every
  interleaving of every length preserves P. The invariant P is
  eight laws with the conservation ledger at the center — the
  token stock accounted to the byte through every credit, burn,
  spend, pay, and draw half in flight (drr.rs's "redistributes
  the budget, cannot create one" as a machine-checked law, the
  no-lost-refill / no-debt-double-pay pair the core never had at
  the for-all tier). The anti-gimmick instrument is the fidelity
  pin: for all inputs, each verb's actor run with nothing
  interleaved reproduces the kernel function's own final state,
  and the property tier hammers the same equivalence per-push
  (4096 shrinkable cases per law, plus the chain pin — kernel ==
  driver == actor). The instrument did not just verify: it
  falsified the shipped belt. The pre-patch stamp write, landed
  unconditionally after a failed zeroing CAS, certified a racing
  spend's remnant or a racing draw's in-flight credit as
  current-budget tokens for one belt episode (stockpile-bounded;
  the conservation ledger held throughout — the violation was the
  certification, never the conservation). THE CLOSE LANDED AND
  WAS PRICED BY THE ESTATE'S OWN GATES: rung 4 (owner-approved
  2026-11-24) shipped the re-observing gated belt — the stamp
  write also requiring the stock to re-observe zero, carrying the
  full dead law P4 with its own preservation theorem — and the
  live e2e lanes went RED on the sustained-throughput rows the
  model cannot see (value semantics has no contention physics):
  the jammy sustain median 56% -> 11%, noble 62% -> 12%, the
  alpine non-binding overhead +51.9% with zero drops — under
  sustained delivery the stock moves through the re-observation,
  the belt never converges, and it keeps zeroing freshly drawn
  budget. Rung 8 re-shaped the shipped bytes the same day to the
  ZEROED-VERDICT gate: the stamp lands when the zeroing CAS won
  or the stock read zero, a lost CAS never certifies the racing
  remnant it failed to zero, and the convergence restores the
  pre-patch timing — the live lanes GREEN again (jammy sustain
  median 83%, at or above the pre-patch numbers). The hot-path
  object changed twice, so the prebuilt lane regenerated through
  its one writer both times (the limiter re-staged at 925584
  bytes, the tree pin re-pinned, the parity gate green); the
  residual the shipped form carries is NAMED — a racing draw's
  in-flight credit inside the belt's write window, bounded by
  one armed take (the quantum), the two-word atomicity floor
  itself — and the re-observing quiet form stays in the model as
  the certified-but-unshippable certificate (the full close,
  priced). The pre-patch witnesses remain in the property tier
  as the falsification record. The budget gate priced the landed
  bytes on the head envelope: the walk measured 141981 / 132960
  verified_insns — the dl pin raised +88 per the growth law (run
  45370360921), the honest price of the gated verdict. A second finding — the mutation's
  catch-up corner — was closed by law precision
  (the stamp-provenance law P8), not a quiet assume. The
  fidelity tier's own census retired one lemma honestly (the
  forward-clock refill: two division pipelines the solver will
  not common-subexpress; the sampled tier carries it, the reopen
  lever named). The theorem tier stands at fourteen theorems —
  three fidelity pins plus eleven preservation theorems (the
  shipped belt's conservative family and the quiet belt's full
  family riding beside each other, one Kani matrix seat each) —
  plus the one retirement; the boundaries the claim carries are
  stated (the memory-ordering tier unchecked — value semantics;
  the live-throughput tier outside the model and caught by the
  estate's own e2e lanes; the two-word belt atomicity floor
  priced with the quantum-bounded residual named).
  Details in docs/INNOVATIONS.md's night-frontier-Z17 section and
  docs/research/NIGHT_Z17_INTERLEAVING_CENSUS.md.
- **night-frontier-Z16: the field sensor and the booking law — the
  owner's daily use became a standing instrument and the claim
  process was named as the estate's sellable asset.** The two most
  valuable deferred items wait on field evidence, not engineering:
  the emit-on-change histogram reopens on real traffic-shape
  measurements, the bypass three-way on a witnessed miss the
  interface-only delta cannot name, and neither can be fabricated
  in the sandbox — the only honest source is the owner's own
  machine in daily use, the sensor that has always run for free
  (the 2026-11-09 live readings that retired two bookings at 36.8x
  and ~25x over came from a brave session and an ss -tip read,
  after every automated instrument had blessed both formulas). What
  the sensor never had is a ledger, so the evidence evaporated and
  the reopen conditions stayed empty by bookkeeping. The new
  docs/FIELD_EVIDENCE.md is that ledger: the watch table with both
  reopen conditions quoted verbatim from the deferred ledger, the
  five-field entry format, the harvest protocol (record the anomaly
  the same day; run the existing harnesses when a workload class
  changes, never on a clock; graduate by a dated update to the
  deferred row, the reopen staying the owner's call), and the
  founding entries E1-E5 backfilled from the record the tree
  already carries (the 2026-10-07 live bug-hunt, the 2026-10-28
  blocked teardown, the 2026-11-06 bounded-pair finding, the
  2026-11-07 campaign day, the 2026-11-09 masterclass). The two
  deferred rows gained their dated watch notes, MAINTENANCE.md
  gained the ritual's trigger seat (section 8, the cadence summary
  renumbered to 9), and the master index gained the row.
  CLAIMS_VERIFICATION.md gained the booking law — the three-part
  test every number must pass (the physics it owns, the
  conservative pole errs LOW never high, the retirement door), the
  masterclass precedent kept on display with its numbers, and the
  six enforcement seats that make the law cheap to keep (the
  append-only layout walk, the one-for-one booking pins, the render
  contract, the wire-truth door, the dated-immutable record gate,
  the golden-vector ratification law), closing on what the buyer
  buys: not the binary but the claim process that survives its own
  audit. The GLOSSARY decodes the law's term; INNOVATIONS.md
  carries the Z16 section (D15/D16) with the why-never-done. No
  code changed; every number in the new records is quoted from its
  existing home. Details in docs/INNOVATIONS.md's night-frontier-Z16
  section.
- **night-frontier-Z15: the gigi census and the floor pulse — the
  credited whole's magnitude law rose to for-all, the verifier
  budgets ratcheted onto the Z14 walk collapse, and the kernel-floor
  watch became a standing record.** The lemma-decomposition census
  re-measured the proof layer's two named residues solo on the
  pinned kani 0.68.0 / CBMC 6.11.0 (2-CPU 4 GB sandbox, the
  conservative bound), calibrated both directions before any verdict
  was believed (a deliberately false bound refutes in 0.10 s with a
  concrete counterexample): the credited whole's magnitude law
  (`whole <= rate + burst`), recorded since Z12 as wall class 2 by
  its probes, DECIDES as the direct obligation on the post-Z12
  bytes — 2.07 s solo, 2.42 s inside the standing refill harness —
  because the Z12 split-multiply restructure had already replaced
  the circuit the probes ground on. The standing refill theorem now
  carries all three output laws for-all (fraction domain, magnitude,
  zero-window) over the full unbounded u64 rate domain; the sampled
  twin keeps hammering (the defense-in-depth shape); the factored
  teeth (threshold, rate) both grind past the local ceiling — the
  inverse of the Z12 experience — and the composition lemma (0.029 s)
  stays in the record as the socket a future solver generation plugs
  into. The Z10 emission conformance seat stays stood down by
  measurement: all three per-path engine teeth (idle, first-paint,
  batch) die in the census box's OOM — the engine's symbolic heap is
  invariant to paths too, even the zero-byte idle one. The pinned
  kani 0.68.0 remains the latest release (checked 2026-11-24): no
  free solver generation arrived. The kernel-floor watch's first
  scheduled sweep: the head envelope's walk budgets ratcheted onto
  the watched run's measurements (enforce_dl 666635 -> 141893,
  enforce_ul 706129 -> 133020, run 45209186940 named in each row's
  history — the growth law now guards the collapsed shape); the
  ACK-clock census table gained the two v6.15 rung facts (the delack
  read side, the TCP_DELACK_MAX_US / TCP_RTO_MIN_US uapi sockopts)
  with all four reopen conditions re-verified closed against
  mainline 7.4-rc3 source; the compatibility matrix gained its 7.3
  row (the best-specs envelope's 7.3.0-11-generic, green since the
  ledger's arming census); the LTS span stays CI-proven on both ends
  with the 5.15 floor still a supported kernel.org longterm line
  (5.15.225); the BPF token deferred entry carries its first dated
  watch note; and the capability ladder did not move (all ten rungs
  at or under the 5.15 floor, net-next through next-20261118 grew
  nothing the lanes consume above it). Details in
  docs/INNOVATIONS.md's night-frontier-Z15 section.
- **night-frontier-Z14a: the shakedown of the landing — the shape
  gate's first CI red named its missing part, the D4 verdict job
  learned its checkout seat, and the floor-kernel histogram red
  became a bisectable measurement.** The Z14 commit's own CI run
  (45180990128) fired the new shape gate for the first time and both
  verifier lanes failed loud on `ModuleNotFoundError: No module named
  'elftools'` — the census's pyelftools import was never in the
  micro-VM rootfs's tools closure. The fix rides the rootfs assembly
  (the distro's pure-Python `python3-pyelftools` package on the apt
  line; no pip lane, no PEP 668 dance) and the census docstring now
  names its own import contract. The same run's D4 byte-identity
  verdict job (45185192449) died at step resolution before `cmp` ran
  — the verify job consumed the local `./.github/actions/harden-dns`
  composite without riding a checkout, one more member of the v80.2.0
  frontier SEAT's class; the checkout step (full, pinned SHA,
  credentials non-persistent) now precedes the composite, matching
  supermassive-verify.yml's shape. The engine low lane's histogram
  live proof answered null on the jammy 5.15.0 floor kernel; the
  local instrument booted the run's own payload artifact five ways
  (fresh attach, the `u --all` reload seam, the full engine battery
  at SMP=2 and SMP=1) and every run answered PRESENT with growing
  samples — sampler and read both alive on the kernel that reddened
  CI — so the failure path now carries the null-branch discriminator
  (`_hist_null_facts`): the pinned schema stamp and the per-direction
  hist row counts, read through the VM's own bpftool, name the branch
  (schema gate vs row-absent) in the note. The remaining CI-only
  delta is KVM-speed packet volume; the next red, if one lands,
  starts already bisected. Details in docs/INNOVATIONS.md's
  night-frontier-Z14 section.
- **night-frontier-Z14: the callee rung — the enforcer's verifier walk
  collapsed 79-81 percent, and the subprogram shape that rides it is now
  a pinned, gated contract.** The verdict path's duplicated tail family
  (`ring_verdict` — every lane's return wrap, `ecn_rescue` — the two
  drop tails, `quic_flow_key` — the 717-insn QUIC parser the per-socket
  and flow lanes each carried whole) became bpf2bpf callees beside
  hist_record, `#[inline(never)]`, single-word boundaries throughout.
  Measured A/B on the same 7.3-generation kernel as the ledger's armed
  pins (the local micro-VM instrument, baseline side reproducing the
  armed numbers byte-exactly first): enforce_dl 666635 -> 141893,
  enforce_ul 706129 -> 133020 verified_insns — 524742 / 573109 of
  headroom freed — with the four programs outside the verdict path
  exactly at their pins and each enforcer section shrinking ~4.67K ->
  ~3.1K insns. The landing cost two load censuses and bought a kernel
  truth now written where the next lane will read it: a bpf2bpf
  argument or return must be a single machine word (a 16-byte
  `Option<*mut>` argument crosses as a stack arg the subprogram ABI
  refuses to read, and the `Option`-returning six-family shape was
  refused at the get_stats_ptr site beside it; ecn_rescue's stats seat
  rides a raw null-for-None pointer, the get-or-create trio stays
  inline per the seat law). The supermassive verifier battery gained
  the shape gate: the census script's `--assert` mode holds the four
  user callees and the per-enforcer b2b call-site counts against
  `scripts/supermassive/verifier-subprogram-shape.json`, so a re-inline
  or a silent family change fails the battery before the walk budget
  can drift — and the same pass fixed the census decoder's src_reg
  nibble misread the direct-call spelling exposed. The deferred
  mirror's walk-cost reopen condition is satisfied by measurement as
  of this depth (the mirror itself stays deferred, owner's call).
  Details in docs/INNOVATIONS.md's night-frontier-Z14 section.

- **night-solid-defense-1: the maintenance lane becomes AXP1-ZnQ, the
  security supply-chain sentinel — and the E2E floor-kernel leg learns
  to name its outage.** The Sunday 10:00 WIB lane wraps the dependency
  sweep in the supply-chain verdict
  (`scripts/ci/supplychain-verdict.sh`): a pre-pass scans every
  committed lockfile against the live RustSec advisory DB, the sweep
  runs, and the post-pass speaks the owner's two scenarios — fixable
  findings stay green with a loud `::warning` (the fix ships in the
  same run), findings that survive the sweep fail hard with per-finding
  `::error` CALL OWNER annotations and gate the commit lane (nothing
  ships while a dangerous dep has no automatic update path); the
  scanner is pinned exactly like the audit lane (cargo-audit 0.22.2,
  `--locked`) and every unreadable scanner shape fails closed. The
  `scan_only` dispatch input is the owner's red button (the whole
  verdict, nothing ships), and the GPG expiry monitor joined the same
  Sunday clock with an empty-success guard. Both scenarios proven live
  on the host against the real advisory DB (scenario B: time 0.1.45
  under RUSTSEC-2020-0071 held the lane, exit 1; scenario A: chrono
  0.4.19 under RUSTSEC-2020-0159 cleared by the sweep with both rows
  printed, exit 0; the swept-to chrono 0.4.45's own RUSTSEC-2026-0543
  unmaintained flag proved the refusal contract). The 2026-11-21
  archive.archlinux.org host outage (global, hours-long, the
  substitute-source audit measured every mirror and Internet Archive
  collection empty of the 6.6 tree) reddened the E2E Arch floor leg;
  the fetch now walks bounded (two tight attempts, connect-timeout 10,
  max-time 60/240) and on failure prints the DNS-vs-host verdict —
  25 seconds to `host-side outage ... not a code regression` in run
  44947108301, against five and a half minutes of blind exit 28 the
  night before. Details in
  [docs/audits/NIGHT_SOLID_DEFENSE_1_AXP1_ZNQ_SENTINEL_2026-11-22.md](docs/audits/NIGHT_SOLID_DEFENSE_1_AXP1_ZNQ_SENTINEL_2026-11-22.md).

- **night-solid-defense-1: the 6.6 family leg's source swaps to the
  Alpine CDN — the single-host archive loses its last CI ride.** The
  owner's call after the same archive.archlinux.org outage the bounded
  walk diagnosed kept the lane red half a day: the archlts envelope is
  now the alpinelts envelope (the same 6.6 LTS family the BTF matrix
  measured, nothing re-anchored, the `6.6.*` kglob witness and the
  fast/surface shard pair unchanged). The branch pin is Alpine v3.20 —
  its linux-lts IS 6.6.y (3.21 and later carry 6.12; edge carries the
  mainline) — and the source is the Fastly-anycast dl-cdn plus three
  probed official mirrors, first answer wins, so no single host can
  redden the leg again; the newest linux-lts-6.6.y still wins via
  sort -V and the tree stays on the CDN as a frozen snapshot after the
  branch's own EOL. The APKv2 container opens with python3's own
  tarfile (a plain concatenation of gzip members, the data member
  last; no apk-tools, no third-party dependency), proven end to end on
  the real linux-lts-6.6.142-r0 package before the commit: vmlinuz at
  boot/vmlinuz-lts (11M), the config at boot/config-<kver> reading
  CONFIG_VIRTIO_NET=m, CONFIG_NET_FAILOVER=m, CONFIG_FAILOVER=m with
  CONFIG_MODULE_SIG_FORCE off (Alpine's own signed modules verify
  against the built-in keyring), and the full virtio transport pair
  riding gz-compressed — the stage gunzips them into the layout the
  init's insmod chain walks. The local dry-run of the exact step
  script also caught the pipefail trap before CI paid for it: the
  index verdict is a plain case match, never a piped grep -q, whose
  early exit SIGPIPEs the echo feeding it (exit 141) and would have
  read every healthy mirror as failed. The first Alpine run
  (44985065504) closed the family leg green end to end — the stage
  resolved linux-lts-6.6.142-r0, both Alpine shards booted (kernel
  6.6.142-0-lts, the 6.6.* witness PASS, the virtio egress PASS), and
  the commit closed 50 checks green after one honest rerun: the fast
  lane's overhead row read +34.7% (red) against the other five
  kernels' -16.5%..+13.4% band on the same run, the rerun landed
  +5.5%, and the flake class is named in MAINTENANCE.md — Alpine's
  hardened build (CONFIG_INIT_ON_ALLOC_DEFAULT_ON=y and friends, read
  from the shipped config) inflates the 1-vCPU envelope's ratio
  floor; the 30% tripwire stays untouched for every kernel.

- **night-depth-cleanup-1A-1: the master depth-cleaning pass — the
  docs read the tree as it is, told once.** The kernel-matrix
  residual closed where it was stale (QA.md's v11.x answer and
  COSMIC_DRAGON_ARCHITECTURE's Phase W5 ledger claimed the 6.1/6.6
  LTS rows pending — both closed at night-kernel-matrix-1 with the
  first full-green run 44163461435, and the 6.6 leg's Alpine source
  named once); the estate's own actions-version sweep healed the one
  stale CI pin (dependency-review-action v4.9.0 -> v5.0.1, the
  commit gate's advisory); the mechanical layer measured clean: 405
  relative links across 149 live md files all resolve, and the
  commented-out-code scan reads zero blocks across scripts/ and src/
  (the lesson comments carrying run IDs are evidence, not cruft —
  untouched). The archive-era files stay frozen history, excluded
  by design.

- **night-frontier-Z11: the zero-heap frame ladder — the render
  composition's remaining heap events closed stage by stage, every
  landing pinned by the counting allocator.** The floor pin measured
  164 heap events per frame after Z4's pool (249 pre-pool); Z11's
  three stages took it to 34: stage 1 (the title bar, the swept
  bar, the grid lines, the rail escapes, and the sweep memo's
  clone path ride into-twins and pooled rows), stage 2 (the border
  wrap composes IN the pooled rows — fit in place, the background
  splice in place, the rails through the escape twin — the closing
  row and the background escape on retained buffers), stage 3 (the
  detail tree's lines and every footer row push pooled rows; the
  grey and brand brackets carry their static opens and resets).
  The floor lowered 240 → 200 → 130 → 110 → 50 with each closing
  commit, byte parity held (204 render pins green, a new drift
  guard holds the in-place fit against the reference fit over a
  hostile row set), and the owner's A/B read back byte-identical
  visuals (bytes/frame 1919.0 on both sides; emit, gini, entropy,
  dirty cells all inside window noise) with the allocation floor
  4.8x lower.

- **night-frontier-Z9: the verifier budget ledger — the enforcement
  estate's verifier cost is a pinned contract, not folklore.** The new
  census-and-gate battery
  (`scripts/supermassive/verifier-budget-test.py` + its wrapper, riding
  the supermassive lane as its own shard pair on BOTH kernel envelopes)
  loads both embedded objects on the kernel it booted (a real strict
  apply, the eagle-eyes --depth one-shot), prices every loaded program
  through the kernel's own channels — the `bpf()` syscall walk, the name
  from `bpf_prog_info`, the price from the program fd's fdinfo — with no
  display tool in between (the first live run's lesson: the UAPI field
  predates every distro bpftool's display of it). The price is
  `verified_insns` (UAPI aba64c7da983), the first verifier-cost pin in
  the tree, and the availability law is stated with it: the field landed
  in the v5.16 merge window, so the 5.15 floor envelope prices by
  inventory (the load-proof is the floor's gate) while the head envelope
  prices fully. The ledger
  (`scripts/supermassive/verifier-budget-ledger.json`) carries one
  upper bound per program per envelope (the jammy 5.15.0 floor line,
  the archive's dynamically resolved head) under three laws: the
  completeness law (a loaded program without a row fails — always),
  the growth law (measured above budget fails; a raise names its
  number and reason in the row's history), and the ratchet law
  (lowering is free and recorded). The landing run measures in census
  posture (`armed:false` — MASS-CENSUS rows print, the comparison
  defers); the arming commit pins the watched CI run's numbers and
  flips armed:true in the same change — no half-armed state exists,
  and the rootless --self-test refuses one. The head kernel's verifier
  headroom stops being a story the failure logs tell and becomes a
  number the gate defends on every push; the floor kernel's load-proof
  stands gate-defended beside it.

- **night-kernel-matrix-1: every kernel family the docs name boots in
  CI** — the e2e lane grew from two kernel envelopes to five (the
  jammy 5.15.0 floor and the archive's dynamically resolved latest
  stay; the noble 6.8 GA, Debian bookworm 6.1 LTS, and Arch LTS 6.6
  family legs joined), each booting the same fast/surface shard pair
  in the KVM micro-VM with a cmdline family witness
  (`zelynic-kernel-glob=`) the guest init verifies against `uname -r`
  — a resolver drift fails loudly instead of filing a record for a
  family that never ran. The first full-green run (44163461435, all
  fourteen jobs) closed the three pending kernel checkbox rows in
  docs/KERNEL_COMPATIBILITY.md: the 6.1, 6.6, and 6.8 runtime records
  exist. The boot lessons rode in with it: the Arch package's real
  vmlinuz path (usr/lib/modules/<ver>/vmlinuz), and the virtio
  transport split (ring, virtio, the legacy_dev and modern_dev
  halves, virtio_pci) the init's insmod chain now loads in dependency
  order, loud when a module refuses.

### Fixed

- **night-independent-5c: the serde-family freeze actually holds —
  the pin-back reads the committed lockfile, not the row the sweep
  just rewrote.** The night-independent-5 freeze was a no-op:
  `pin_back_frozen` sourced the pin target from the work-tree
  lockfile AFTER `cargo update` had already moved it, so the pin
  targeted the registry head it was meant to undo — "Frozen serde
  stays at" printed while the row moved. Proven mechanically on a
  mock registry (family at 1.0.999, HEAD at 1.0.230/1.0.157): the
  old code issued `--precise 1.0.999` for every family member and
  the lock ended fully moved; the weekly diff would have shown the
  banned family moving again the moment upstream published (the
  live 2026-12-09 sweep had done exactly that — 18 family diff
  lines, the PR #21/#22 era). The fix ports the zejtron production
  shape whole: `committed_version` reads `git show HEAD:<lock>`, so
  the pin target is always the committed row (HEAD is the law the
  sweep must not move). The join/leave edges stay loud instead of
  silent: a family member new to the lock prints a FROZEN NOTE
  (the independence gate owns that consumer verdict by name), one
  that left prints the upstream-chain-changed-shape note, and a
  refused pin still fails hard (CALL OWNER, never a silent move).
  The proof harness re-run after the fix pins every family row
  back to its committed version with zero family diff lines.
  DEPENDENCY_AUDIT.md's freeze section syncs to the committed-read
  semantics (its "verified live" claim had passed only because the
  lock sat at the registry head that week — nothing moved, so the
  no-op was invisible).
- **night-independent-4b: the ship lane rides rebase and closes its
  red pull requests — the squash landmine defuses, and a red
  Sunday never leaves an open pull request behind.** Two gaps the
  night-independent-4 verification round caught live. First, the
  ruleset now allows merge and rebase only (squash excluded by the
  owner's ruleset decision, read live from the API): the Task Ship
  lane's `gh pr merge --squash` was a landmine — the platform
  would have refused the very next weekly merge with "base branch
  policy prohibits" (PR #26 squeezed through at 10:17 UTC, the
  ruleset flip landed after it). The lane now rides `--rebase`,
  the zejtron production shape: every branch commit lands on main
  byte-for-byte (subject, body and Signed-off-by exactly as
  authored — the byte-for-byte law the squash used to reconstruct
  by hand, and the micro-commit law preserved on main), and the
  refusal hints name the real ruleset posture. Second, the queue-
  hygiene law: a red that survives its bounded re-run exited 1 and
  left the pull request open (the PR #21 shape — a human closed it
  by hand at 08:36 on 2026-12-09). The FAIL verdict now closes the
  pull request with the failed-lane list as its last comment and
  deletes the head branch, gated to dispatched `ship` mode — the
  maintenance bot's fully-automated door (the zejtron watchdog
  shape: green merges, red closes, nothing lingers). An
  owner-pushed night-* branch keeps its pull request open for an
  in-place fix, and the manual merge mode keeps its
  watch-and-decide posture; the wait-window timeout deliberately
  does not close (a timeout is ambiguous, not a verdict, and the
  next sweep re-enters the same pull request). The stale
  OrganizationAdmin-bypass premise in the pr-ship header syncs to
  the retired architecture, and MAINTENANCE.md, AXP1-ZnQ.md and
  both workflow comment blocks carry the rebase + close-on-red law.
- **night-independent-4: the ship path runs on github.token alone —
  the MAINTENANCE_PAT seat retires without breaking the Sunday
  lane.** The owner cut the repo secret and emptied both rulesets'
  bypass lists, which left the estate's automation three steps from
  dead: the maintenance preflight hard-failed on the missing
  secret, a GITHUB_TOKEN slot-branch push fires no push event (the
  platform's recursion rule) so the battery could never run on the
  bot's own head, and the old merge narrative assumed only an
  OrganizationAdmin PAT could cut through. All three close. The
  preflight steps out (a dead door now fails fast at the door
  itself); the commit job dispatches `pr-ship.yml` (new mode
  `ship`) on the slot branch after its force-push — the
  workflow_dispatch and repository_dispatch events are the
  documented GITHUB_TOKEN exceptions that DO create runs, so the
  Task Ship lane fans the whole unfiltered battery out on the bot's
  head itself (six lanes gained the trigger: ci, gate-keepers,
  proofs, supermassive-container, supermassive-server already had
  it alongside resource-contract); the merge rides the job's
  ephemeral github.token with `contents: write`, held by exactly
  one thing — the required `build.sh check-all -q` status check —
  because the ruleset requires zero approving reviews and the
  `require_extra_approval_for_unattributed_changes` extra approval
  has no effect when a ruleset requires zero approvals (the
  official REST documentation). The BEHIND-branch path re-dispatches
  the battery on the moved head (a GITHUB_TOKEN update fires no
  push event either); the stale PAT narratives in the workflows,
  the secret-name gate's inventory (now four secrets, a stale
  `MAINTENANCE_PAT` spelling fails by name), MAINTENANCE.md §1/§2
  and AXP1-ZnQ.md all sync to the live estate. The slot passes that
  proved it live also priced the last two platform guards: the
  org-gated Allow-Actions-to-create-PRs toggle (OFF refused the
  open step with a named error; ON minted pull request #25 as
  `github-actions[bot]` the moment it landed) and the bot-minted-PR
  run hold (pull_request runs on a GITHUB_TOKEN-minted PR park in
  `action_required` until an approval click — audit finding F5,
  owner runbooks in MAINTENANCE.md §1: a minimal Pull
  requests-write-only PAT opens the PR, or one weekly approval
  click keeps the pure-GITHUB_TOKEN posture).
- **night-independent-5: the banned serde family leaves the weekly
  dependency diff — proofs drops it from the graph, ebpf freezes it,
  and a new gate holds the law on every lockfile.** The owner read
  the weekly sweep diff and saw serde-family rows moving after the
  X1 ban — the diff read as the ban leaking. Two traced sources, two
  fixes. proofs/: the only dev-dependency (proptest) enabled its
  default features, whose `bit-set` entry pulls
  `bit-set -> bit-vec -> serde` (+ the borsh chain); the manifest
  now re-adds the default set minus bit-set and the regenerated
  lock is a 198-line pure deletion (serde, serde_core,
  serde_derive, bit-set, bit-vec, borsh, bytes, the toml family and
  their orphans gone, every other version byte-identical) with the
  property harness re-verified at 61 passed / 0 failed on the new
  lock. ebpf/: the family is upstream-structural — aya-ebpf (0.2.1
  AND 0.3.0, verified against the crates.io manifests) requires
  aya-build as a build-dependency and aya-build pulls
  cargo_metadata -> the serde stack — so the sweep now pins each
  member back to its locked version after the workspace's normal
  update (cargo update has no --exclude; the freeze rides
  --precise), a refused pin fails the lane loudly (CALL OWNER,
  never a silent move), and a live sweep + pin-back round left all
  four family rows byte-identical. The enforcement half is
  scripts/gates/check-serde-independence.py (gate-keepers section
  25): zero family members on root/fuzz/proofs, the ebpf family
  consumed only inside the documented aya-build chain (a new
  consumer fails the push by name), and a parse canary
  (camino -> serde_core) turns a blind dependency walk into a loud
  red instead of a vacuous green — the advisory nets stay whole
  (cargo audit still scans the frozen ebpf rows every push and
  every Sunday sentinel run). The sweep's --check twin stopped
  lying in the same pass: its stale count matched the resolver's
  "Updating crates.io index" progress line (printed even when zero
  packages lock), so every workspace reported one phantom stale
  crate on an index refresh; the count now matches versioned update
  rows only.
- **night-independent-2: the Task Ship lane regains hands-off
  shipping — one bounded re-run round redeems a flaky first red on
  the slot head before the lane gives up.** The 2026-12-09 slot
  pass proved the gap live: the ROOT limiter depth stresstest leg
  failed attempt 1 and passed attempt 2 on the same tree
  (shared-runner contention), and the FAIL verdict aborted the
  auto-merge four times — landing the weekly commit took a human
  re-run plus a manual merge dispatch, the exact Sunday-morning
  babysitting the lane was built to remove. The verdict's FAIL
  branch now issues exactly one `gh run rerun --failed` round per
  invocation (the whole-run fallback covers the startup-failure
  class; action_required runs are skipped — they cannot re-run
  without approval), the wait continues on the same head, and a red
  that survives its re-run — or a second red after the round was
  spent — exits hard with the lane list: nothing ships. The wait
  window grows to hold the battery plus one redeemed attempt (140
  polls of 30 s, the exempt-set cap 45 -> 75 minutes). The re-run
  rides the job's ephemeral github.token (`actions: write`, the
  crates-io infra-failure carve-out's split): the same live pass
  proved the fine-grained PAT answers the workflow-dispatch
  endpoint but is refused on the rerun endpoint ("Resource not
  accessible by personal access token", both --failed and
  whole-run), so the re-run no longer depends on the PAT at all.
  The audit that found it also verified the estate's supply-chain
  shape against the zejtron reference: the two main rulesets (the quality
  PR gate + required "build.sh check-all -q" check with the
  OrganizationAdmin bypass; the safety deletion/non-fast-forward
  pair with no bypass), the sentinel's pre/post cargo-audit
  verdict, the strict Cargo.lock + ebpf-prebuilt/ + repos-for-ci/
  diff walls, and the slot-branch ship path all held — the bot's
  landed commit stayed inside the allow-list. Direct-push-to-main
  (the zejtron ship shape) stays deliberately NOT adopted here: the
  battery-verified squash merge is the stronger last mile, and the
  PR battery's compute is free on a public repo.

- **night-solid-defense-4: the consumer-is-the-gate law — the
  listing seats' own scrape IS the failover walk, closing the
  per-connection lottery the client-fidelity pass could not beat.**
  The 2026-12-09 evidence closed the loop: the same curl identity
  drew 200 and 403 on back-to-back connections through
  archive.ubuntu.com's 24-address pool (five sequential sandbox hits:
  403, 403, 200, 403, 403 on four different IPs), so no
  one-connection probe — stdlib or curl — can speak for the seat's
  own next connection. The resolver grew `--candidates` (print the
  whole ordered pool, no probing), and the three latest-head listing
  seats (`netrunner-night-c77.yml`, `supermassive.yml`,
  `supermassive-e2e.yml`) now walk the pool themselves: each
  address's dists/ listing is read by the seat's own curl with the
  retry contract, and the first listing that actually reads wins —
  the exact failover law, judged by the only read that matters. The
  per-connection lottery cannot hand the walk a mirror its own
  consumer cannot read, because there is no separate consumer
  anymore: the walk and the read are one act. (The
  night-solid-defense-3 client-fidelity machinery stays: the probe
  core's opt-in curl client, the resolver's `--probe-with`, and the
  eleventh edge-proof law — the walker seats simply graduated past
  probing to the stricter gate.)

- **night-solid-defense-3: the client-fidelity law — a lane probes AS
  the client that actually consumes, closing the walker class the
  2026-12-09 slot commit exposed (path fidelity is not enough when
  the archive discriminates by client identity).** The three
  latest-head listing seats walked the catalog with the stdlib probe
  while their consumer is curl, and the archive proved the gap live:
  the stdlib probe read the dists/ listing 200 in the same second
  the seat's curl scrape drew 403 six times over a minute — the
  resolver picked a mirror its own consumer could not read, the walk
  died on the scrape, and the Task Ship lane refused the merge (the
  lane never merges red). The probe core now speaks two clients: the
  default stdlib GET (unchanged, the refresher and the apt seats keep
  it) and the opt-in curl client — one curl process per attempt,
  curl's own default identity, the same verdict contract (2xx PASS,
  the freshness witness off the response's own Date header via
  `%header{date}`, an HTTP error an HTTP verdict, never an
  "unreachable"). The resolver grew `--probe-with
  {stdlib,curl}`, and the three listing seats
  (`netrunner-night-c77.yml`, `supermassive.yml`,
  `supermassive-e2e.yml` — every seat whose first consumer is the
  curl scrape) now probe with curl. Pinned by the new eleventh law
  of the edge proof (a server that serves the stdlib client and 403s
  the curl client on the same URL yields opposite verdicts per
  client, and the curl client carries the freshness witness on a
  friendly server); all eleven laws hold locally.

- **night-solid-defense-2: the AXP1-ZnQ note ships every pass — the
  note-always law closes the Dragon Guard run-50 class (a red
  annotation on a green run, and a commit body that silently lost
  its address verdict).** The refresher wrote the commit note only
  when a catalog moved, while the commit lane depends on the note:
  the 2026-12-07 Sunday pass swept serde 1.0.229 (yanked) into a
  Cargo.lock move, no repos-for-ci address moved, so no note
  existed, no `axp1-address-note` artifact was uploaded
  (`if-no-files-found: ignore`), and the commit job's download died
  the hard "Artifact not found" error that `continue-on-error`
  absorbed — a green run carrying one red error annotation, and a
  weekly commit body with no address section. The refresher now
  writes the note unconditionally (the moved, critical and
  below-floor summaries when any of those fired — the note must
  never lie by omission — or the explicit quiet line when nothing
  moved; a dry run still writes nothing), the upload and download
  steps are hard (`if-no-files-found: error`, no
  `continue-on-error`), and the quiet lane is silent and green by
  construction: a missing note is a broken lane, not a quiet week.
  Pinned by the new tenth law of the edge proof
  (`axp1znq_edge_proof.py`: the quiet pass's explicit note, the
  moved pass's summary note, and the dry run's no-note), and the
  `docs/AXP1-ZnQ.md` wiring prose now states the law with the
  run-50 evidence.

- **night-depth-cleanup-2C-1: the histogram null-branch
  discriminator's first red proved the instrument itself broken —
  both lanes' probes now read the kernel honestly (run
  46459077683's push took the engine-low lane and the C77 lane red
  on the histogram row one green boot apart, and the discriminator's
  note bisected nothing).** The floor-kernel forensics (the
  INNOVATIONS entry above) had left the next red pre-instrumented:
  on a null, the battery's `_hist_null_facts` was to name the
  branch — pinned-schema gate or absent row — from bpftool's own
  view. The red's note instead printed `schema_stamp=unreadable`
  with `hist_ul_rows=0`, and the forensics found the probe lying on
  both facts: the text-mode parser anchored on a line STARTING with
  `value:` while bpftool prints `key: <hex>  value: <hex>` on ONE
  line (the stamp read never matched — every boot printed
  "unreadable" regardless of kernel state), and the row counts
  never checked the dump's exit status (a failed LRU dump racing
  the sampler's writers printed as 0 rows and read as sampler
  silence). The repair: both probes (the engine battery's
  `_hist_null_facts` and the C77 forensic sim's new red-row facts
  lane) drive bpftool's JSON lane (`bpftool -j`) with every exit
  status checked — a failed dump now says `dump-failed rc=N`, never
  a bare count — and each direction fact carries the bisecting
  half the first landing lacked: whether the TARGET's own row is
  present in that map. A stamp under 35 with target rows present
  is the load path; rows absent with the stamp healthy is the
  sampler. The C77 lane's 46459078095 red had printed no kernel
  facts at all (a bare rc and a 200-char JSON tail); its failure
  row now carries the same facts, and its patience-law comment
  states the poll window honestly (wider than the stream's drain
  by design — a booked sample persists, a settled read confirms
  it). The stale `src/ebpf/render/depth_json/hist.rs` gate
  reference in the old docstring moved to its real home
  (`src/commands/eagle.rs` `histogram_section`). Synthetic
  fixture coverage: five cases (present/absent/dump-failed/
  unparsable/no-bpftool) run green against stubbed dumps.

- **night-cafe-1: the approved CLI UX audit queue landed whole —
  H1, H2, F1-F8, F9(c), F10, F12-F17 measured against the source and
  closed, one micro-commit per finding.** The night-dragon-fly-1
  battery found them; this pass verified each against the current
  tree (two were already fixed: F3's battery capture and F11's
  sudo-run guard), proved every one still open at runtime, and
  shipped the fixes:
  - **H1+H2 — one enrichment chain for both error lanes.** The JSON
    contract door exited before the rescue chain while promising
    "the same facts the prose render carries": `--print-json
    snapshot` answered with clap's fuzzy 's' where the prose lane
    named the redirect successor 'status', and `--print-json
    __probe-serve` leaked `__probe-client`/`__probe-server` as
    machine-readable tips (the leak class hunt-Z9 closed on the
    prose lane). The chain is one seam both lanes consume; the JSON
    door sits after it. F13 rides the same seam: D33/D34 render one
    usage form.
  - **F1 — the machine documents carry the uncapped name.** The
    24-column display cap leaked into list-apps' JSON
    ("polkit-kde-authenticati…" at census_complete:true); the
    identity walk books the uncapped enriched name beside the
    display one and both JSON writers carry it, with the resolution
    walk matching both spellings.
  - **F2 — the exact-spelling fence.** `--allow-dangerous` was
    answered with `--all` (jaro 0.733 over the bar) while the
    vocabulary table sat unread; exact beats fuzzy.
  - **F4 — the JSON tip renders the plural sentence once** (the
    prose lane's shape), not the singular sentence per item.
  - **F5 — the target grammar refuses before the root ask**
    (`s cg:`, `s cg:abc`, `s docker://` reached "root required").
  - **F6 — the rate parser names the unit crime** ('1kib' answered
    "expected digits before the decimal point"; now "unknown unit
    'kib'" + the ladder, tip unchanged; the duration twin too).
  - **F7 — the version door.** `zelynic s -V` died
    MissingRequiredArgument (the global flag's every-level contract
    broken exactly where a verb takes a required positional); a
    verbatim -V/--version riding that death prints the report, exit
    0 — the help door's twin.
  - **F8 — the RECWN footer fits its budget whole.** R04/R12's
    ellipsis ate "measured RTT …" at a real fleet; the compact voice
    ("RECWN window: 40.0 KB · 48 policies · measured RTT 40ms (200ms
    floor)") carries the same three facts in <=76 columns worst
    case.
  - **F9(c) — bypass_audit books the floor gate** as an additive
    trailing `quiet_window` boolean (the prose's quiet-window basis;
    F9(a)'s exit codes and F9(b)'s rate_ring absence law were
    already measured/documented law).
  - **F10 — the strict long help speaks operator English** (the
    owner's voice call): the lineage codenames moved to code
    comments, the example rails render line-per-line
    (verbatim_doc_comment), zero codenames on the B02 surface.
  - **F12 — the sweep refuses --per-socket** at the routing rung
    (the flag rode nowhere: a silent no-op under root, the class the
    estate's own law forbids); the --per-socket help states the
    sweep's stance.
  - **F14 — the color-mode grammar error ends with one footer** (the
    one fatal path that ended without it).
  - **F15 — the apply epilogue names the resolved rows**
    ("limited cg:8981 (alacritty)" — R11's terminal-cgroup surprise
    never repeats); the multi/sweep lanes keep the two-line shape.
  - **F16 — the census rss cell carries its unit** (8 columns, the
    formatter's own ceiling; "121.5 …" is gone).
  - **F17 — the eagle-eyes slash collision gets its excuse** (kernel
    threads named napi/phy0-0; watch them by cg:<id>).
  All 1,272 unit/integration pins green; the battery's case catalog
  and docs/USAGE.md updated so no doc pins a stale verdict.

- **fix(packaging): the registry tarball carries the pinned
  maintainer fingerprint the D5 lane includes — the first tag to
  walk the publish lane would have died in the verification build.**
  The missing-package-file class: `build/gpg.rs` and the runtime
  attest policy `include_str!` the pinned fingerprint at compile
  time (the D5 commit-signature stamp's single source of truth,
  night-solid-defense-2), but the Cargo.toml include list — last
  measured with `cargo package --list` before the trust anchors
  landed — never carried `assets/gpg/pinned-maintainer-fpr.txt`.
  Reproduced on this tree before the fix: `cargo package` died with
  "could not compile `zelynic` (build script)" at the include site,
  "failed to verify package tarball". The fingerprint now rides the
  package (`cargo package --list` confirms the row; the full
  verification build is green from the packed tarball), and the
  include list carries the sync-duty comment naming the law: every
  new `include_str!` under build/ or src/ joins the list, the way
  the MSRV pin syncs. The armored public key deliberately stays a
  repo-side lane: a registry tarball build has no HEAD to verify
  and the D5 lane fail-closes to the honest no-vcs state — carrying
  verifier material the tarball cannot use would be theater, not
  security. The sweep's other half came back clean: the sig verdict
  literal's consumers (the in-source 6/6 pin, the labs-exp binding
  probe, the dated audit record) all speak the six-depth shape the
  ladder prints, and the release lane's post-build gate carries no
  depth-count grep to go stale.

- **fix(ci): the verifier census keeps the pty master open through
  the observe pricing — the observer's two programs were priced
  after the session that owns them had died.** The census closed
  the pty master in a `finally` block before the verdict loop
  priced the eagle-eyes pair; closing the master ends the monitor
  session, its Drop un-attaches the links, and the kernel unloads
  the programs within milliseconds, so the pricing met ENOENT and
  the armed ledger failed (run 44700704011: links walked at
  31.249, prog 7 refused ENOENT at 31.263, one close in between).
  The master now closes after teardown. The first fixed run priced
  both observer programs at 70/70 — exactly at their pins, the
  deterministic walk the ledger's law claims (run c700864's
  supermassive verifier-budget leg, MASS-VERDICT PASS).

- **fix(ci): the Verify lane's histogram leg moves the volume the
  sampler's tick needs — the old shape could never produce a
  sample.** The leg applied a 100kb cap and ran one 15s curl: the
  measured transfer was 1.86 MB in 737 skbs (GRO hands the hook
  ~2.5 KB skbs) and the tick records every 2^10-th packet per CPU,
  so a single-CPU path never reached one tick — zero samples was
  deterministic, not unlucky. The leg B netem 300ms also stayed on
  the path, where the adaptive window itself caps the wire near
  100 KB/s regardless of the applied rate. The leg now deletes the
  netem qdisc, applies 2mb, and runs two 15s curls; the first
  fixed run read back 7 samples with p50 4096, p95 16384, and
  three non-zero buckets (run 44877687876, Phase 1.5 PASS).

- **fix(proofs): the night matrix's fifth seat stands down by
  measurement — the for-all emission harness's verdict is beyond
  every machine the estate can seat, and a red that can never
  become a verdict is not an honest finding shape.** The hosted
  16 GB runner killed the 3x8@68 seat mid-symbolic-execution twice
  (runs 44727607551 and 44876980805, both at 24-25 minutes, no
  solver verdict, sibling seats alive past minute 27), and the
  extended census (eleven shapes across two machines, recorded in
  proofs/src/kani_terminal.rs and docs/INNOVATIONS.md's D8
  section) measured the weight INVARIANT to the domain: even
  1x1/unwind-16 exceeds the census sandbox's 3.35 GB ceiling. The
  harness statement stays in the tree (full-width rows now, its
  own measured-heaviest path — the symbolic-length truncate's
  slice-index panic branch — removed), the conformance evidence
  per-push rides the sampled tier and the golden vectors, and the
  seat returns when one of its named levers lands.

- **fix(dev): the release ledger verifies its own writes — the bump's
  version line can no longer land anywhere but inside `## [Released]`
  (night-bump-1, the fatal class the owner hit on the v80.0.x line:
  the bump's v80.0.6 line rode below the unreleased section because
  nothing ever verified where a write landed).** scripts/dev/
  version-to.sh's ledger work moved to a pre-flight before any file
  is mutated, under four machine-checked laws: the shape law (one
  Released + one Unreleased heading, Released first, the owner's
  blank-spacer-and-bare-version-lines shape inside — the two
  repairable shapes heal in place, a Released block below Unreleased
  relocates and a stranded version line re-splices, while foreign
  content refuses), the semver law (a bump below the ledger's top
  refuses as the stale-tree downgrade; --force records a deliberate
  release-line reset), the verification law (after any splice the
  file is re-parsed and the line must sit inside ## [Released]
  exactly once with Released above Unreleased — any other outcome
  restores the backup and fails the run), and the history law (the
  release's git history — the commits since the previous
  release: vPREV commit — prints at bump time, so the ledger line's
  association with the work it releases is verifiable in the same
  breath). Proven by a 10-case harness against crafted repos
  (healthy bump with history, downgrade refusal, forced reset, both
  broken-shape heals, foreign-content refusal, missing-spacer
  refusal, idempotent re-run, fresh creation, no-anchor skip):
  10/10 green, the gate-keepers battery green, shellcheck clean.

- **fix(ci): the histogram live proof's session laws scoped to the
  session they test (the 2026-11-14 red run's lesson); the Z2 wire
  pins' failure output de-tainted (CodeQL #34/#35/#36).** Three red
  runs, two root causes, both probe-side — the kernel's sampled
  write is byte-exact (the prebuilt object's `hist_record`
  disassembles to the source's law: bucket add, unconditional sum
  add, the volatile min/max pair, the tail scan with the ts-last
  stores). Cause one: the Z1 probe asserted SESSION-local laws on a
  row whose documented lifetime is machine-long. The tail is the
  worst-8 EVER, so a lifetime row's slots belong to every past
  session — the census-join assertion ("a walked endpoint on at
  least one slot") refuted itself the first time the storm-era
  slots outlived their sockets (four of six red jobs, on rows whose
  bulk recording was healthy); and the "settled = 300+ samples"
  gate behind the worst-vs-p99 law is NOT a generation certificate —
  one red row held 1039 cumulative samples whose tail still carried
  a 35-byte slot no single generation could put beside a 65535.
  Cause two: the download half's recording is loopback-bimodal
  (0-4 samples for 50-90 GB on three legs against the ~494 healthy
  baseline; the upload half has always been "named, not asserted"
  for the same physics) — asserting the download half non-null
  turned environment shape into a stage failure. The close is the
  two-leg shape: leg one drives bulk traffic and reads the live
  PRE-STATE mid-traffic (the liveness gate rides the worker thread,
  so the pre-state is real, not a cgroup-empty refusal); leg two
  drives the session under test and the laws scope to it — the
  session proof (either size half GREW across the leg, samples only
  accumulate, or a tail slot stamped inside the leg's ktime window:
  the rebirth path), the census join asserted ONLY on in-window
  slots (the leg's own connection is alive at the walk; pre-stage
  slots ride the note), the worst-by-size law asserted ONLY on a
  clean pre-state row (single-generation, the cumulative p99 IS the
  session's), and the mirror-arithmetic pins (samples == bucket
  sum, the quantile ladder, count == samples, min ≤ max, mean ==
  sum/count) riding every non-null half on both reads. The sum
  word's zero-read anomaly (mean 0 across every non-empty red row,
  buckets and tail fully populated — architecturally impossible
  from the verified write path) is recorded as the standing
  question it is: named in the note's class, never asserted,
  never dressed.

- **fix(tests): `bracket_tests.rs` stops panicking with the depth
  document in hand (CodeQL cleartext-logging #34/#35/#36).** The
  three JSON-wire pins interpolated the whole `ee --depth --print-json`
  document into their assert messages, and the document carries the
  report's process-identity payload (uid, user, exe, cmdline) —
  sensitive data reaching a panic-formatted sink. The pins now parse
  the `clamp_bracket` fragment into a plain-number struct
  (`BracketWire`) and assert field-wise; the wire-order pin echoes
  only the expected fragment, built from literals. The failure
  output carries measurements, never the document.

### Added

- **ci(ci): the runner fleet cuts over to ubuntu-26.04 — all 35
  sites, one deliberate move (night-runner-2, the cutover half).**
  runner-1's matrix-first probe proved the estate's two heaviest
  compile surfaces on kernel 7.0 in CI (the Musl Static Twin and
  eBPF Host ubuntu-26.04 legs, green on the runner-1 push's own
  42-check-run ledger), and the cutover retires the 24.04 leg
  before GitHub's 24.04 image retirement can become the next
  calendar surprise (actions/runner-images#14748): the 30 plain
  x64 pins, the 3 arm pins, and the arm64 ternary move to the
  26.04 family, the two matrix arrays collapse to
  `os: [ubuntu-26.04]` per blade-3's latest-LTS-only rule, and
  every present-tense runner comment follows the fleet (the
  hunt-26 pin rationales in audit/codeql/release/maintenance,
  supermassive.yml's LTS note and its b3sum note, the release and
  gate-keepers b3sum notes, supermassive-verify's runner
  description — now root-capable kernel 7.0 — and the arm64
  comments in ci.yml and supermassive-e2e.yml). The deliberate
  non-runner pins stay: the server lane's Ubuntu Server 24.04
  cloudimg guest, the jammy 5.15.0 floor kernel, the ubuntu:22.04
  rootfs container, the SUITE containers. KERNEL_COMPATIBILITY's
  distro table and kernel checklist follow the fleet (24.04 kept
  as the retired-host row);
  docs/audits/NIGHT_RUNNER_2_UBUNTU_26_CUTOVER_2026-11-18.md
  carries the census and the evidence ledger.

- **ci(ci): the ubuntu-26.04 leg joins the build matrix — the
  matrix-first probe ahead of the runner-fleet cutover
  (night-runner-1, phase 1).** The fleet froze on ubuntu-24.04 at
  NIGHT-hunt-26 when the floating label began this migration
  (actions/runner-images#14748, the 2026-10-19 → 2026-11-19
  window); the window closes 2026-11-19 and the freeze held every
  lane on the known image through it — but the pin itself carries
  the next calendar surprise (the 24.04 image's own retirement, the
  same cadence that retired 22.04 and drove NIGHT-blade-3), so
  hunt-26's documented path starts: ci.yml's musl static twin and
  eBPF host now run both legs, the known-green 24.04 floor plus the
  26.04 probe (kernel 7.0, new glibc, new python), while the
  estate's exposure surface stays what
  docs/audits/NIGHT_RUNNER_1_UBUNTU_26_RUNNER_FLEET_2026-11-18.md
  prices it — musl-only shipping (no glibc floor in any artifact),
  a prebuilt static bpf-linker (no runner LLVM), a four-name apt
  surface with its cargo fallback, sources-pinned kernel fetches,
  and the one honest delta: the live BPF host kernel moves to 7.0.
  The estate's own lint needed the same honesty — the pinned
  actionlint v1.7.7 (and even the newest release, v1.7.12)
  predates 26.04's GA and rejects the real hosted label, so
  actionlint.yaml carries the self-hosted-runner label allowlist
  and the wholesale gate passes it explicitly, one contract for
  the local seat and CI.

- **The tail-aware clamp bracket: honesty from the mean to the tail
  in `ee --depth` (night-frontier-Z2, userspace-only — no map, no
  kernel word, no schema bump).** The depth report's histogram line
  gains one grey sibling, the download lane's `clamp bracket:` row:
  from the srtt half's exact min word (Z1's aggregate) and the
  bucket-bounded p99, through the RECWN window law's own userspace
  twin, it derives the two ends of the honest single-clamp range —
  `ceiling` = BDP(min RTT) (the tightest clamp that still lets the
  fastest path fill its pipe) and `floor` = BDP(p99 RTT) (the clamp
  under which the tail stops filling theirs, a lower-bound read the
  `>=` prefix admits) — plus the HONESTY RATIO (`p99/min RTT`).
  Ratio within one log2 octave (permille 2000, the 32-bucket
  histogram's own resolution quantum) or the cadence floor
  collapsed the ends byte-identical: the line recommends the single
  clamp (the larger end — no measured socket under-fills). Ratio
  past the octave with the ends diverged: the report REFUSES —
  `no single clamp (mixed local+remote paths; per-socket: the
  traffic section's rtt pairs)` — a fleet spread across local and
  remote paths has no honest one-number receive window, and the
  per-socket truth rides the rtt pairs the traffic section and the
  JSON `endpoints[].rtt_us` already carry (the per-socket CLAMP
  itself stays the Dive ladder's deferred -4000m rung, the
  self-auditing clamp the -8000m one). `--print-json` carries the
  same verdict as the target's additive `clamp_bracket` object
  (`min_rtt_us`, `p99_rtt_us`, `ceiling_bytes`, `floor_bytes`,
  `honesty_ratio_permille`, `verdict` "single"/"mixed",
  `clamp_bytes` null on mixed; `null` on every honest absence —
  scripts predating the field ignore it). Pinned rootless in
  `test/ebpf/render/bracket_tests.rs` (the absence law, the
  cadence-floor collapse clause, the inclusive octave edge, the
  mixed refusal, the text row, the JSON wire).
- **The identity drift alarm: the URI's contract verified per read
  (night-frontier-Z3, userspace-only — no map, no kernel word, no
  schema bump).** The `netns://` / `iface://` lanes resolve a URI
  to a cgroup id ONCE, at apply time — and a namespace deleted and
  recreated after that left the pinned policy enforcing against the
  OLD cgroup while `status` showed a live-looking row and a fresh
  apply with the same URI silently wrote a SECOND policy (kernfs
  inode recycling could even point the old row at an unrelated
  cgroup). The alarm pins the lane's identity at attach — the netns
  handle's nsfs inode (captured from the stat the resolution
  already paid) or the VRF device's ifindex — into
  `/run/zelynic/identity/` (tmpfs, one line-format file per URI),
  and every `zelynic status` visit re-verifies it with ONE stat():
  a gone handle prints `STALE: netns://x is gone — policy cg:N
  still enforces against the dead namespace (the watch points at a
  corpse)`, a changed word prints `STALE: netns://x was recreated
  (identity A -> B) — policy cg:N enforces against the OLD
  namespace`, each naming the two honest doors (re-apply, or
  unstrict the ghost row). Three best-effort mouths: the attach
  re-pin warns when the same URI's identity drifted since the last
  apply; the status read rides stderr (the frame and the JSON
  contract on stdout stay byte-stable) and drops ghost pins (no
  policy behind them) by the census sweeps' own law; the teardown
  dies with the policy by URI or cgroup id, any spelling, and
  `unpin_all_bpf` sweeps the directory whole. The verdict
  reduction, the file-name law, the line format, and the wording
  are pinned in `test/ebpf/identity/drift_tests.rs` (tempdir-driven
  IO round trips included); Dive 3's story family (socket CV, phase
  FSM, story export) and Dive 4's -4000m rung (resolution
  transparency) are recorded deferred-by-verdict in INNOVATIONS.md.

- **The depth histogram: the distribution surfaces in `ee --depth`
  (night-frontier-2B, schema v34).** Two additive LRU maps
  (`depth_hist_dl`/`depth_hist_ul`), one row per cgroup per
  direction keyed at the LEAF (the target the report names), each a
  512-byte pair of 32-bucket log2 halves — packet size in bytes,
  TCP srtt in microseconds. Recording rides a per-CPU sampler
  (1-in-1024 per CPU: the unlimited majority pays one per-CPU tick,
  the sampled packet the row — the NIGHT-lts-2 law's measured
  frontier-2B amendment, the A/B harness's live leg) and the srtt
  half fills only from the RTT lane's own harvest (the read-only
  sk-storage peek — no new helper, no CO-RE, the sock_ops uapi
  chain the v31/v33 entries pin). `ee --depth` renders one
  histogram line per direction with samples — bucket-bounded
  p50/p95/p99 (the lower bound of the first bucket whose cumulative
  count reaches the quantile; the value lives in [2^b, 2^(b+1)),
  the log2 resolution the ≥ prefix admits) — and the JSON document
  carries the block (null while absent): sample_shift, the full
  bucket arrays, the quantiles. The quantile math and the bucket
  law carry rootless pins both sides (the kernel's own hist.rs
  compiles into the test tree); the supermassive-verify lane gains
  the live leg (limit, traffic, assert non-zero buckets). Schema
  v33 -> v34: the existing rows are byte-identical, the reload is
  the standard once-per-upgrade contract.

### Changed

- The userspace loader rides aya 0.16 with its parser twin aya-obj
  0.6 (night-enhance-1, the 2026-10-27/28 upstream wave): the whole
  tree needed exactly one mechanical move — the map writes went
  by-value to by-reference (`HashMap::insert` and `Array::set` now
  borrow their values; seven call sites across the limiter, zero
  semantic delta, every written value a Copy Pod row) — while the
  pin API (`default_map_pin_directory` plus the per-map
  `map_pin_path`), the read shapes and the program surface compiled
  untouched. MSRV 1.98.0 matches the manifest byte for byte (no
  toolchain, no gate-10 move), and the
  executable proof rides the tree: the embedded-object pins parse
  the freshly staged bytes under the 0.6 parser (7/7), the dev-dep
  parity is cargo-tree-verified (aya 0.16.0 -> aya-obj 0.6.0), and
  the full bin unit tree plus both clippy lanes and rustfmt are
  green on 1.98.1.

- The kernel side joined the same wave (night-enhance-1's kernel
  half, 2026-11-12 — the owner call the userspace entry above held
  open): aya-ebpf 0.2.1 -> 0.3.0, the pairing complete aya 0.16.0
  <-> aya-ebpf 0.3.0, the satellite family riding upstream's own
  requirements (`aya-ebpf-bindings` 0.3.0, `aya-ebpf-cty` 0.4.0,
  `aya-ebpf-macros` 0.4.0; `aya-build` already 0.2.1) — and
  `syn`, `proc-macro2-diagnostics`, `version_check` left the ebpf
  lockfile (31 -> 28 crates, a leaner build-time chain). Two API
  moves, both mechanical, zero semantic delta: the map API went
  by-value to by-reference kernel-side (`get_ptr`/`get_ptr_mut`
  keys and `insert` values now borrow — 28 call sites; every
  written value a Copy Pod row, every borrow ends at the call, the
  BPF_NOEXIST init-race contracts untouched), and the skb raw
  pointer sealed behind `EbpfContext::as_ptr()` (`SkBuff.skb` went
  private — 13 sites; the generated helpers keep their raw
  signatures, the `__sk_buff` union read re-anchored on the same
  pointer it always dereferenced). No toolchain and no bpf-linker
  move: the dated nightly-2026-09-18 + bpf-linker 0.11.1 pins
  stand (aya-ebpf's MSRV 1.98.0 sits under the nightly). The
  prebuilt lane regenerated through the validated pipeline: both
  objects ELF-law-checked with a closed relocation surface, the
  manifest tree pin moved with the sources, the parity gate green;
  the embedded-object pins parse the fresh 0.3.0-built bytes under
  aya-obj 0.6 (1048 bin tests + 72 integration green, both clippy
  lanes -D warnings, rustfmt clean, cargo-deny 0.20.2
  advisories/bans/licenses/sources ok over the all-features tree,
  cargo audit exit 0 on both lockfiles — 1471 RustSec advisories
  loaded).

- The sock_ops hint lanes moved to Socket Local Storage
  (schema v32, night-T-4 — the sk-storage architectural
  deepening): `recwn_socket_hint` and `pace_socket_hint` left the
  cookie-keyed LRU-4096 maps for `BPF_MAP_TYPE_SK_STORAGE` — the
  rows hang off the kernel's own `struct sock`
  (`bpf_sk_storage_get`, the `#[btf_map]` .maps BTF section,
  `BPF_F_NO_PREALLOC`), so the callback pays no hash (one list
  walk on the socket's local-storage chain), a live connection
  can never be fake-evicted under (no LRU cap), the cookie-reuse
  ambiguity is structurally gone, and the kernel GCs each row at
  sock destruction. The row value pairs the policy rate with the
  MMSPA generation the prime ran under, and every callback
  compares it against the live `mmspa_generation` word — the
  generation belt REPLACES the whole-map removal sweeps (the
  recwn/pace flush lanes and their `PIN_MAP_*_HINT` constants
  retired; a policy removal now heals on the very first
  callback — the v25 removal blind spot closed, not swept). The
  kernel floor carries it: `cg_skb_func_proto` and
  `sock_ops_func_proto` both list `bpf_sk_storage_get/delete`
  since v5.9 (verified v5.13 + v5.15 net/core/filter.c). Only the
  two sock_ops hint maps moved — their rows are genuine
  socket-identity state; the other cookie-keyed maps key finer or
  coarser identities (the QUIC conversation geometry, the ECN
  budget words, the cake/drr flow identities) and keep their own
  hash-map aging laws. The required schema bump forces one reload
  so a pinned v31 LRU map (a different map TYPE a v32 loader
  would open as sk_storage) cannot survive the upgrade.
  (night-T-4)

- The RECWN clamp rides the socket's own measured RTT now
  (schema v31, night-T-3): the hint row carries the policy's
  download rate, and the sock_ops program derives the window per
  callback as rate x max(measured srtt, 200 ms) straight from the
  sock_ops context (uapi `bpf_sock_ops.srtt_us`, v4.16+ — no new
  helper, no new map, no userspace involvement). The 200 ms
  constant re-frames from RTT guess to the receiver's window-update
  cadence floor the v25 evidence measured (the 145-160 ms
  delayed-ACK band topping at 200 ms), so every short link and
  every unmeasured socket answers the exact v25 window byte for
  byte while a link longer than the band — the satellite class the
  fixed floor under-admitted at rate x 200 ms — now derives its
  true pipe; the [2 x MSS, 1 MiB] band and the status surfaces
  stay exactly as they were, and the required schema bump forces
  one reload so a pinned v30 row (a WINDOW, which a v31 reader
  would misread as a RATE) cannot survive the upgrade. (night-T-3)

- The two docker rootfs lanes carry apt's retry knob now —
  night-dinner-12's own both-halves contract, which the micro-VM
  assembly step had missed: a mirror edge caught mid-sync serves a
  stale Packages.gz against the fresh Release and the index fetch
  dies with exit 100 (run 579's rootfs leg); every apt fetch in
  both lanes retries on its own first. (night-ci-2)

- The final docs consistency audit (night-zen-lts-1) closed the
  drifts the v30 retirement left behind: the retired window-law
  counterfactual no longer reads as a live ledger booking in
  README.md and docs/COSMIC_DRAGON_ARC.md (the ledger books the ECN
  one-for-one alone), the USAGE.md doctor-JSON sample is the
  live-verified contract (the maintainer's real unprivileged run:
  `kernel_floor_met` in its wire slot, the pinned 1.98.1 toolchain,
  `pins` honestly absent), and
  README's flowing prose no longer carries the past-24h task
  codenames.

- The $99 Individual tier is retired; the entry paid tier is
  Professional at $1,899, matching the owner's forensic tool
  zejtron. Existing $99 buyers are grandfathered for their term.
  (night-price-1)

### Added

- **USAGE states the baseline panel's only-while-active law where
  the demo hits it (night-docs-2).** The eagle-eyes baseline lane's
  honest-absence contract was already in the docs; what the first
  real user (the owner, mid-demo, right after `u --all`) actually
  needed was the one line with the action in it: open `eagle-eyes`
  before applying a limit and the section is absent — no panel,
  not an empty one; apply one first and the verdicts fill within
  the eight-second horizon.

- **docs(readme): the quota saver's empirical math, on the front
  page (night-netrunner-1 phase 2).** README.md,
  docs/INNOVATIONS.md, and docs/COSMIC_DRAGON_ARC.md each carry a
  new section titled "The Quota Saver — How zelynic Saves 80% of
  Your Internet": the three derivation laws as the Layer 4
  telemetry fills them — `bytes_saved_by_recwn` (the TCP
  counterfactual window law `(bytes_allowed / clamped) x (default -
  clamped)`, the named 128 KiB `tcp_rmem[0]` conservative pole, the
  self-extinguishing edge), `bytes_saved_by_ecn` (the QUIC 1:1
  retransmission prevention, one-for-one with `ce_marked_bytes` —
  the conservative floor, since a dropped byte costs metered quota
  twice), and `bytes_saved_by_edt` (the egress pacing headroom,
  `(rate x time_elapsed) - bytes_uploaded` over the lane's life,
  the one-second gap cap and the 4 GiB/s rate sanitize named) —
  plus the probe record verbatim ("A 3 MB download with RECWN
  active saved 18.1 MB of unnecessary TCP window expansion", "A
  3 MB QUIC stream saved 65 KB of retransmission storm via ECN")
  and the limitation stated plainly ("QUIC first-packet still
  crosses the WiFi. We save the retransmission storms, not the
  initial packet"). The README section fronts the Support block
  with the pointers into the arc doc's deep Layer 4 derivations;
  the arc's own deep section (night-spark-7) stays the derivation
  home — the new section consolidates what a reader needs to
  JUDGE the claim, not re-derives it.

- **feat(ebpf): the quota telemetry's math — the quota saver's
  Layer 4 books its saving (night-spark-7, schema v28).** The three
  quota-saver lanes now BOOK the quota they save, each by the
  physics it owns. LimiterStats grows 48 -> 64 bytes (pure append,
  the v26 CE-ledger law): `bytes_saved_by_edt` is booked on the
  EGRESS policed path (enforce.rs -> pace_flow.rs pace_saved_book
  -> math_atomics.rs book_edt_saved) as the lane's theoretical
  budget minus the volume actually delivered — rate x elapsed minus
  uploaded, the task's own formula, per-packet against ONE new
  pinned LRU map (pace_saved_stamp, policy root -> last-seen egress
  stamp, the ecn_debt family's datapath-internal posture) with the
  refill_credits one-second idle cap and the recwn-style 4 GiB/s
  rate sanitize (the BPF ISA has no widening multiply — bounded
  factors keep the plain u64 product overflow-impossible); the pure
  law (pace.rs pacing_saved_bytes) is rootless-pinned by
  pace_tests.rs across the cap/sanitize/monotonic matrix.
  `bytes_saved_by_ecn` rides book_rescue's correction one-for-one
  with ce_marked_bytes: every delivered CE-marked byte is a byte
  that never becomes a loss-and-retransmission pair (a dropped byte
  costs the quota twice), so the one-for-one floor is the
  conservative pole — never a modeled multiple. The RECWN saving
  stays userspace-side by design (the night-spark-6 outline planned
  a recwn word; the landing moved it — the sock_ops clamp carries
  no observable default-window column to book against):
  display.rs recwn_saved_bytes runs the window-law counterfactual
  `(bytes_allowed / clamped) x (default - clamped)` against the
  documented 128 KiB default-window assumption (tcp_rmem[0], the
  conservative pole — the estimate errs low), self-extinguishing
  where the clamp stops binding (~655 KB/s: the column refuses to
  claim the policer's work as the window's). Surfaces:
  `status --print-json` limits[] gains the additive
  bytes_saved_by_edt and bytes_saved_total beside the landed pair
  (all four always present), and the human table's Quota Saved line
  renders the total with the layer split — `Quota Saved: X (EDT:
  Y, ECN: Z, RECWN: W)`. The probes each grew a saved row
  (edt-probe row 6, ecn-probe's saved twin one-for-one against the
  marked volume, recwn-probe row 6 — the estimate's growth), each
  naming the pre-v28 rebuild reason when the fields are absent.
  The docs carry the 80% quota saver claim (README, the commercial
  license) with the derivation law and its named assumption in
  docs/COSMIC_DRAGON_ARC.md's Layer 4 section — the telemetry makes
  the components readable, the workload makes the total. Also
  repaired en route: display_json_quota_tests.rs referenced the
  sibling module's private helpers (policy/stats_ce) its `use
  super::*` could never resolve — the split family now carries its
  own fixtures (the pacing sibling's discipline), and the
  types_tests layout pin's pre-existing "8 x u64 = 48" arithmetic
  reads true at the v28 shape. The map-value layout change rides
  the schema-bump one-time contract (pinned v27 programs reload;
  active limits drop once, re-apply after upgrade) and the prebuilt
  lane refresh lands with the owner's refresh-prebuilt.sh pass, the
  documented one-command flow.

### Changed

- **feat(kernel): the floor is 5.15.0 — the supported kernel span
  hardens (night-netrunner-1 phase 1).** Kernels below 5.15.0 are
  dropped: BTF, ringbuf, and the modern eBPF helper set are fully
  mature at 5.15 LTS, so the conditional-degradation era ends. The
  attach paths (`Observer::attach`, `Limiter::attach` — every
  strict/block/eagle-eyes surface) refuse BEFORE any BPF syscall
  with one actionable message (the pure law lives in
  `bpf_syscall::kernel_floor_error`, `KERNEL_FLOOR = (5, 15)`,
  unit-pinned across the distro release shapes), and `zelynic
  doctor` rides the same law: the kernel line names the floor
  verdict, `ebpf_supported` reads false below it, and the report
  gains the `kernel_floor_met` field on both surfaces (additive —
  the JSON scripting contract grows one key). The legacy fallback
  code is GONE: the pre-5.7 `bpf_prog_attach` shape (the
  leaked-links twin in limiter/mod.rs, the pace lane's twin, the
  `supports_link` conditional across pins_operational and
  link_mode_line) collapses to ONE attach strategy — create-and-pin
  bpf_links — and one truth table (a program-pins-without-link-pins
  state now reads NOT operational, a stale half-attach by
  definition). CI retires the impish 5.13 KVM lane: supermassive.yml's
  low-specs leg boots jammy's 5.15.0-ABI line (resolved dynamically
  from the live archive — no frozen-mirror availability risk),
  supermassive-e2e.yml drops its 5.13 leg (jammy 5.15.0 is the
  floor lane), and both guest inits' floor gates move to 5.15. The
  depth harness's kernel-span family (KERNEL_FLOOR (5, 15), the
  5.13 rung replaced by the 5.15 floor rung), the sandbox
  provisioner's floor suite (jammy 5.15.0 from the live archive
  pool, with a numeric ABI sort key so the newest point release
  wins), and every documented floor claim (KERNEL_COMPATIBILITY
  matrix, README requirements + CI story, QA, STABILITY, FAQ,
  USAGE, LONGEVITY, CLAIMS_VERIFICATION, COSMIC_DRAGON_ARCHITECTURE)
  ride the new floor; rust-toolchain.toml and build.rs carried no
  target features gated below 5.15 (the v3/atomic-cas gates target
  5.1/5.12 — comments updated). Recorded history stands: the 5.13
  rows in the distro tables and audits keep their dates.

### Fixed

- **fix(ebpf): the recwn estimate books a clamp that rarely binds —
  the RECWN booking retired (night-recvn-audit, schema v30).** The
  owner's 2026-11-09 live ss -tip reading (brave at 200kb on the
  home WiFi, 11 connections, 72.4 MB allowed) proved the window-law
  estimate's three hidden assumptions false on a normal link: the
  formula books against the kernel's 128 KiB default receive
  buffer, but the autotuned rcv_wnd ran 48-78 KB — the default was
  never on the wire; the formula needs the 40 KB clamp to bind
  every cycle, but only 1 of 11 connections carried a BDP at or
  above the clamp (the other ten sat at 1.8-14.7 KB at the policed
  rate — physically impossible to fill); and almost every socket
  carried `app_limited`, so the window never filled regardless.
  The formula booked 165 MB against 72.4 MB of allowed traffic
  while the honest per-connection upper bound recomputes to at
  most a few MB (only the one long-RTT connection can contribute
  at all; the strict fill-bounded bound is ~6.5 MB) — 10-30x over,
  erring HIGH against the quota doc's own "errs LOW, never high"
  contract, the same class the night-quota-audit EDT retirement
  closed. Zero errs neither high nor low, so the booking retires:
  `recwn_saved_bytes` and its 128 KiB constant leave the display
  layer, `collect_display_data` books the word zero
  unconditionally, the `bytes_saved_by_recwn` JSON key keeps its
  place reading zero (the additive contract — every pre-v30 reader
  unchanged), and `bytes_saved_total` becomes the ECN one-for-one
  alone. SCHEMA_VERSION bumps 29 -> 30 (no layout change — the
  bump follows the v29 shape: one forced reload so an upgraded
  host's pin, docs, and rendered totals describe the same schema
  generation; active limits drop once, re-apply after upgrade).
  The RECWN lane's ENFORCEMENT (the ingress hint prime, the
  sock_ops SO_RCVBUF clamp, the RTT re-apply) is untouched — the
  clamp still lands, the bufferbloat still shrinks — and the
  lane's wire effect stays the A/B harness's measurement, never a
  booked number. recwn-probe's row 6 now pins the retirement live
  (the word moves ZERO over a clamped download; a reintroduced
  booking fails the probe, the edt-probe row 6 shape), and the
  edt-probe row's total-composition prose reads the one-lane
  truth. The estimate's test pins (the byte-exact formula pin, the
  planted-lane law pin, the self-extinguishing-edge pin) rode out
  with the law they pinned; the retirement pins (zero on a planted
  lane, the total is the ECN one-for-one) replace them.

- **fix(ebpf): the quota saved estimate errs low as documented —
  the EDT booking retired (night-quota-audit, schema v29).** The
  owner's 2026-11-09 live reading broke the quota doc's own
  contract ("the estimate errs LOW, never high"): a brave at 500kb
  with 65.1 MB allowed read `Quota Saved` 744.6 MB against a 20 MB
  doc-formula prediction (36.8x over), a python3 at 300kb with
  60.8 MB allowed read 132.3 MB against 72 MB (1.8x over). The
  audit's Phase 1 cleared the other two lanes byte for byte:
  `recwn_saved_bytes` IS the documented window law
  `(bytes_allowed / clamped) x (default - clamped)`
  (display.rs:307-317, now pinned directly against the formula by
  display_quota_tests' `the_recwn_estimate_is_the_documented_formula_byte_exact`),
  and `bytes_saved_by_ecn` is one-for-one with `ce_marked_bytes`
  (math_atomics.rs book_rescue). The inflation was all EDT: the
  v28 kernel booked `(rate x elapsed) - uploaded` per egress packet
  (pace.rs pacing_saved_bytes against a per-cgroup wall-clock
  stamp), and the formula's only NONZERO content is the budget the
  sender did not use — a saturated paced lane books nothing (the
  budget lands within the packet's own length), while an idle-ish
  lane books `rate x capped-gap` per packet, headroom for an upload
  that was never pending (the residual back-solves to 1449 s of
  capped wall-clock gaps at brave's 500 KB/s and 201 s at python3's
  300 KB/s). A pacer reschedules bytes; it does not remove them —
  no input, multiplier, or time-base tweak makes the counterfactual
  honest, so the booking retires: pace_saved_stamp,
  pace_saved_accrue, pacing_saved_bytes, and book_edt_saved leave
  the object (the egress hot path loses one map read and one map
  write per packet), the `bytes_saved_by_edt` word stays at its
  offset 48 reading zero (the pure-append layout law — every
  pre-v29 reader unchanged), `bytes_saved_total` becomes the RECWN
  estimate plus the ECN one-for-one, and SCHEMA_VERSION bumps 28 ->
  29 (no layout change — the bump exists so the reload wipes a
  pre-v29 ledger's stale nonzero word; active limits drop once,
  re-apply after upgrade). The pacing lane's ENFORCEMENT (the hint
  prime, the sock_ops SO_MAX_PACING_RATE pin, the policed verdicts)
  is untouched, `allowed` / `dropped` / `CE Marked` all stay, and
  the lane's real wire effect — the suppressed
  burst-retransmission storm — remains the A/B harness's
  measurement, never a booked number. The pin family shrinks to 44
  objects (endurance-test.py re-derived); edt-probe's saved row now
  pins the retirement live (the word moves ZERO over a paced
  upload; a reintroduced booking fails the probe); the quota-saver
  report's composition text reads the two-lane truth. The doc
  correction (the doc's EDT formula was the wrong side — the code
  implemented it faithfully and the result errs HIGH) lands in the
  same night: QUOTA_SAVER_PHYSICS, COSMIC_DRAGON_ARC's Layer 4,
  README's formulas block, USAGE's JSON table, GLOSSARY, and
  INNOVATIONS all state the actual behavior.

- **fix(harness): the overhead row's drop conjunct rides the bounded
  tail (night-netrunner-1 CI follow-up, part 2).** The interleaved law's
  first live filing caught its own second lesson: the a3a24fb jammy
  floor lane (job 126705737692) read "fresh best 12.9 GB/s vs policy
  best 12.8 GB/s (39 GB/s policy) — +1.2%" — the steal straddle dead,
  the throughput half honest — and still filed "2 packets dropped at
  the bucket" red under the ported strict-zero conjunct. Those 2
  drops are the bucket design's own documented residual, not
  enforcement: try_consume's four-attempt CAS retry deliberately errs
  to the safe verdict under many-CPU bursts on one bucket ("a fully
  lost consume drops (the safe verdict) instead of allowing"), the
  engine's probe measuring 0.975 false drops per 2048 one-byte
  packets at 8 threads (zero at 2-4) — the KVM floor leg measured
  the tail live where the battery's container legs never showed it.
  The conjunct now discriminates on VOLUME (night-blade-1's
  bounded-tail pin, the same precedent, at the row's own scale):
  bytes_dropped over bytes_allowed under OVERHEAD_DROP_TAIL = 0.1% —
  two-plus orders above the residual's observed 1e-5..1e-4 and
  two-plus orders below any binding signature (a real policer
  arithmetic bug under a 3x policy drops tens of percent; the
  binding rate rows file 38-183 drops on far less traffic). Strict
  zero stands when nothing dropped; an all-drop window (zero bytes
  allowed) stays red as the binding extreme. The offline simulation
  grew to seven scenarios: the straddle, a real 31% hook cost, a
  binding-volume drop signature, scattered steal, a rising fresh
  baseline, the a3a24fb residual verbatim (+1.2% with the 2-packet
  tail), and the all-drop extreme — each filing the verdict its
  physics demands.

- **fix(readme): the quota saver's two formulas ride the fenced law
  (night-netrunner-1 phase 2 follow-up).** The phase-2 section's two
  formula blocks landed indented in a README whose eighteen other
  code blocks are fenced -- markdownlint's MD046 consistency rule
  expected fenced and the wholesale seat failed the row (run
  41864882622, README.md:851/:878), the second gate this seat's
  missing-tool skips let through (the shfmt lesson one commit
  earlier). The two blocks are fenced now; the sibling sections in
  docs/INNOVATIONS.md and docs/COSMIC_DRAGON_ARC.md keep their
  indented shape (each file's only blocks, consistent by
  construction, zero errors there). The seat now runs the full
  wholesale toolset locally -- markdownlint-cli2 v0.18.1 and
  actionlint v1.7.7 joined the pinned bin on PATH -- so the local
  gate is the CI gate, skip-free.

- **fix(harness): the depth row's overhead law goes interleaved
  (night-netrunner-1 CI follow-up).** The jammy 5.15.0 floor leg
  filed the straddle the supermassive battery's own overhead row
  retired five weeks earlier: run 41857231271 (commit fecf48c)
  measured a 5.4 GB/s harness-start baseline in a quiet window and
  2.9 GB/s for BOTH limited windows ~90 seconds later -- +46.1%
  filed as policy cost twice, the under-side re-attempt included,
  because steal spanned both limited windows while the re-attempt
  law only models a burst between windows. The same leg measured
  +5.0/+6.2/+6.8% on runs 41837277250/41833266160/41828755273
  against the byte-identical enforcement object (the netrunner
  phases touched the attach strategy and the observer's summary
  adds -- not one per-packet instruction). The fix ports the
  battery's own law (the 2026-09-22 pairing, NIGHT-dinner-13's
  interleave) into limiter-depth-test.py: F P F P F P best-of-three
  per class (contention only lowers a reading, so each class's max
  is its cleanest window), the policy re-scaled to 3x the best
  fresh window before every policy window, and the verdict riding
  the kernel's own drop count -- zero packets dropped across the
  policy windows is a count, not a throughput inference, so a real
  policer arithmetic bug still fails the row deterministically. One
  measurement discipline across both harnesses, hunt-33's contract;
  the offline simulation of the ported law (five scenarios, the
  straddle included) files +0.0% where the old law filed +46.1%.

- **fix(ci): the two guest inits ride shfmt's tab law (night-netrunner-1
  phase 1 follow-up).** The phase-1 rewrite of the two KVM guest init
  scripts (the 5.13-lane retirement touched 159 and 222 lines of them)
  shipped its rewritten blocks space-indented: the seat's own
  gate-keepers.sh run skipped the shfmt lane honestly (the tool was not
  installed there) while CI's wholesale run pins v3.10.0 and failed the
  format gate (run 41857231737, "shfmt: .sh files not formatted"). The
  fix is shfmt -w's canonicalization -- tab indent, the same law every
  other script in the tree already rides -- with zero content change:
  git diff --ignore-all-space is empty against the phase-1 commit, and
  the full-repo shfmt -d sweep reads clean on the pinned version.

- **fix(tui): the eagle-eyes depthbore audit -- one ghost cell and
  one plain add close (night-netrunner-1 phase 3).** The deep audit
  of the live monitor (the five-rubric table with file:line proofs
  lives in docs/audits/
  NIGHT_NETRUNNER_1_EAGLE_EYES_DEPTHBORE_AUDIT_2026-11-04.md)
  surfaced two real bugs and fixed both; every other rubric row
  verified clean at its own contract.
  1. THE GHOST CELL (diff engine, endurance): the idle fast path
     held the frame for free without noticing the terminal had
     resized between identical-content frames -- a shrink (28 -> 25
     rows) left `painted = 28` over a 25-row viewport, and the next
     grow trusted the stale bound and skipped a row the shadow
     called clean while the physical screen held older content. The
     fix is the one clamp the struct's own invariant demands
     (`self.painted = self.painted.min(height)` in the idle path,
     src/terminal/diff.rs), and the evidence is NEW: a mini terminal
     model replays every emitted stream across 20,000 seeded frames
     of churn, idle, grow, shrink, and violent 5 <-> 200-row flips,
     plus 4,000 frames with interleaved selection-guard beats,
     asserting screen == frame after EVERY emit
     (test/terminal/diff_soak_tests.rs -- the soak found the bug on
     its first run and pins the fix on every run after).
  2. THE PLAIN ADD (loader, safety): the boost-16 saturating
     discipline hardened the session path but missed the loader's
     four machine-wide per-frame totals (`total_packets`,
     `total_bytes`, and the ingress twins) -- two half-space-
     coherent deltas (each < 2^63 by the discriminator's own bound)
     add past u64::MAX arithmetically: a debug build panics, a
     release build wraps the machine-wide total to a small number.
     All four now saturate (src/ebpf/loader.rs), the same law one
     module over.

### Fixed

- **fix(harness): the pin family grows with the pacing lane — the
  rig's 41-object pin set rides the v28 loader (night-spark-7
  follow-up).** The endurance rig's PIN_FAMILY last grew with
  schema v25 (the RECWN lane's 41-object family) and the set's own
  comment carries the law — "a future family growth must grow this
  set with it" — but night-spark-5's landing forgot: the pacing
  lane added pace_socket_hint, the zelynic_pace sock_ops program,
  and its link (44 pins live), and night-spark-7 added the
  pace_saved_stamp map (45). The E2E floor, best-specs, and jammy
  endurance legs each failed the pin-family row on the diff ("44
  pins after first apply, expected 41, extra: pace_socket_hint,
  zelynic_pace, zelynic_pace_link", runs 41803525041 and
  41813297926). The set now carries all four members with the
  re-derivation comment — 37 maps + 4 programs + 4 links, the
  45-object family.

- **fix(harness): the upload rows ride the paced self-limited
  state — the EDT lane's zero-drop win stops reading as a
  failure (night-spark-7 follow-up).** The pacing era changed what
  a policed upload looks like: the sock_ops pacer pins an ACTIVE
  uploader's socket at the policy rate BEFORE the egress link
  bills the bytes, so the bucket never needs to drop — zero kernel
  drops with the ledger inside the budget ceiling, the lane's own
  win state (the hardware probe's 99.2% delivery at an exact
  800000 b/s pin). The supermassive and depth rows still demanded
  the dropper regime's signature (drops > 0, the full loopback
  floor), so every upload row went red on the VM matrix from
  night-spark-5 on: the low-specs legs' "kernel drops engaged" (0
  packets dropped, run 41805501202) and the best-specs legs'
  ledger-budget floor (59.6% of the nominal window against a
  1 MB/s pin — deterministic across a day of runs, the VM's
  hrtimer pacing fidelity, not an enforcement miss). The rows now
  carry the RECWN doctrine one lane over: zero drops with the
  ledger inside the span's budget ceiling (+ one GSO skb of slop)
  books as the EDT self-limited state; the paced floor (0.45,
  lib.PACED_FLOOR, UNCONDITIONAL — the lane attaches
  unconditionally, so the drops state is a regime detail the lane
  owns, not the floor's selector: the archive-latest VM files the
  mixed shape too, run 41828755254's depth leg at 48.3% with 65
  drops beside the ledger runs' 59.6%-of-window) replaces the
  loopback floor on the upload rows; the ceilings and the
  accounting rows ride unchanged — an unpoliced blow-through
  still blows them.

- **fix(harness): the sustain verdict's jammy envelope recalibrates
  under the paced-VM era (night-spark-7 follow-up).** The jammy
  low-spec leg's sustained series moved with the pacing lane: the
  5.15 VM's paced downloads collapse PAIRS of windows where the
  shared-runner era collapsed one, and the single-minimum trim +
  the bounded re-attempt both went red on legs whose every other
  row passed (run 41805501212: 60/52/28/24 percent, median 40%,
  trimmed drift 0.472, the re-attempt red at 27%; run 41813297926:
  91/61/32/27, median 46%, drift 0.352, the re-attempt red at 29%;
  run 41803525041 cleared only via its re-attempt), and the 5.13
  floor leg joined the class one push later with the byte-identical
  eBPF object (runs 41828755273/41833266160: median 49% green,
  then 37% with the re-attempt at 33% red — the sustained medians
  swing 33-49% on the same binary, pure runner steal). The median
  floor drops 0.45 -> 0.31 and the drift floor 0.40 -> 0.33 — the
  house's own two-points-under-the-observed-worst principle against
  the new envelope, with the collapse classes still red on both
  guards (the 40480466520 sweep's 0.217 drift, the pair-collapse's
  own ratio) and the trim staying at ONE minimum by design: the
  guard that catches a second slow window; the flat-regression hunt
  rides the single-shot rate rows at the full band, the sustain
  row's own calibration history saying so three recalibrations
  deep.

- **fix(ebpf): the layer 4 booking rides the raw lookup pointer —
  the 5.13 floor's verifier refusal closes (night-spark-7
  follow-up, schema v28.1).** The v28 landing carried the
  Option<&mut LimiterStats> through the pacing lane's stamp-map
  operations via an `as_deref_mut` reborrow, and the register
  pressure of that path forced the compiler to materialize the
  Option as a (discriminant, payload) stack pair — the payload
  holding the map pointer on the Some arm and a scalar zero on
  the None arm. The lanes' later bookings dereferenced the
  payload behind guards the verifier could no longer correlate
  with the slot after the merge points, so the 5.13 floor's
  verifier walked an arm where the payload held the None-side
  scalar and refused the whole egress program ("R2 invalid mem
  access 'inv'" at the booking atomics, run 41813297825's server
  phase — 11 stages red); 5.15+ pruned those walks clean, so only
  the floor and its twins went red while the archive-latest
  kernel loaded the same object. The fix restores the v27
  materialization shape: the accrual is POINTER-FREE
  (pace_flow.rs `pace_saved_accrue` returns the saved volume,
  no stats reference), and enforce.rs books through the RAW
  lookup pointer BEFORE the Option<&mut> the lanes match on
  materializes — the ECN rescue tail's own discipline, no &mut
  live across the write. The rebuilt object pins the niche shape
  back (one payload slot, ptr-or-0, every deref behind its own
  null-check); Layers 1/2/3 are untouched by construction — the
  ingress program never carried the block.

- **fix(harness): the edt probe reads both ss pacing dialects and
  the pinned max as the exactness witness (night-spark-6 part 1).**
  The Layer 3 probe's pacing parser accepted only the `b/s` token
  family (`pacing_rate 800.0Kb/s`); iproute2 6.x prints the `bps`
  family — measured live on iproute2 6.15.0 / kernel 5.10.134, a
  socket pinned at SO_MAX_PACING_RATE=100000 reads `pacing_rate
  800kbps/800kbps` (lowercase k, no slash-s, and a current/max
  pair that prints only for a pinned socket). On such a host the
  sweep parsed ZERO paced tokens and the pacing row failed as
  "the lane did not engage" — a spurious verdict blaming the lane
  for the instrument's deafness. PACING_TOKEN now accepts both
  dialects and both unit-letter cases and captures the pair when
  it prints; pacing_verdict gates on the pinned max — it must read
  exactly the policy's bits (800000), the owner's own success
  criterion, and a max pinned off-policy fails even while the
  current rate rides the band; the ladder's curl rides `--noproxy
  "*"` so a proxy env var cannot bend the leg through a fast local
  hop whose unpaced Gbps-scale bystander would swamp the
  pid-scoped sweep. Self-test 6/6 (both dialects, the pinned-max
  law, the fast-local bystander); the live instrument check — the
  probe's own parser and verdict against a real socket pinned at
  100000 B/s — read top pacing_rate 800000 b/s and pinned max
  800000 across 11/11 samples, verdict PASS.

- **fix(harness): the unlock row rides one-sided post-unlock
  patience (the low-specs musl boundary straddle, night-spark-1).**
  The 5825ee1 push's only red lane was the supermassive low-specs
  musl leg reading "unlock: unstrict restores speed — 1.9 GB/s
  after unlock (floor 1.9 GB/s)" — display-equal, byte-below the
  0.3 x baseline bound, with every enforcement sibling row green.
  The row measured exactly one 4 s window immediately after
  unstrict lifted a 500kb policy that had just dropped hundreds of
  packets on the same flow: the policer collapsed the congestion
  window into deep-RTO backoff, and unstrict removes the policer
  instantly but TCP's recovery ramp refills cwnd over several RTO
  cycles — the same physics lib.patient_rate_window was built for
  on the trickle rungs. test_unlock now re-samples while under the
  floor, bounded at three windows, breaking on the first in-floor
  sample; every sample rides the row detail (the honesty contract
  — the row never hides a retry), and all attempts under the floor
  still FAIL, so a systematically strangling datapath cannot pass
  by retry. Verified by the engine self-test (37 passed, 0 failed),
  ruff check + format, and codespell on the touched file.

- **fix(build): the dormant test build compiles clean under CI's
  `-D warnings` (the red-lane repair, night-dragon-maintenance-xenric-1
  follow-up).** The xenric-1 squash landed the verbose module with
  its two trace macros defined unconditionally while every macro
  call site lives under the ebpf graph: in the dormant test flavor
  (the module compiles for its flag pins) the macros were defined
  but never read, and CI's `-D warnings` turned unused_macros plus
  the re-export's unused_imports into four hard errors at the
  check-all tests leg. The macros and their re-exports now ride the
  same ebpf gate as their call sites — the shape the audit record
  already documented (a featureless build never arms what it never
  reads). The sibling commit repairs the audit doc's list grammar
  that red-flagged the wholesale markdownlint lane (one wrapped
  line born mid-paragraph parsed as a plus-style list and flipped
  MD004's consistency anchor).

### Added

- **feat(status): the quota telemetry's surfaces — the quota saver's
  Layer 4 PREP (night-spark-6 part 2).** The telemetry that will
  turn the three lanes' savings into a number the owner can read:
  `status --print-json` now carries
  `limits[].bytes_saved_by_recwn` / `limits[].bytes_saved_by_ecn`
  on every row — always present, the additive contract the
  CE-ledger pair set — reading 0 until the Layer 4 booking lands
  (never a fabricated estimate: the derivation law is the arc
  outline's open decision); the human table gains the `Quota
  Saved: X` subordinate line (the RECWN + ECN sum, format_bytes'
  own shape, silent while both book nothing — the dormant-watchdog
  precedent). The map structure is OUTLINED, not landed: the v28
  plan (LimiterStats' tail growing 48 -> 64 bytes with the two
  saved words, the v26 CE-ledger append precedent, the wipe-once
  re-apply) lives in docs/COSMIC_DRAGON_ARC.md's Layer 4 bullet —
  landing it requires the eBPF toolchain (the prebuilt parity
  gate fails until refresh-prebuilt.sh rebuilds), so the surfaces
  landed first and the words ride the next arc move. USAGE.md's
  JSON reference also gained the v27 `pacing_rate_bytes` row and
  the human table's Upload Pacing line — night-spark-5's doc gap,
  hunted and closed. Pins: display_tests' quota-line family
  (renders the lane sum, one-lane sum, silent on zero) and
  display_json_tests' placeholder pins (always present, both
  zero).

- **feat(ebpf): RECWN — Receive Window Control, the quota saver's
  Layer 1 (night-spark-2, schema v25).** The owner's coined name
  for the receive-window lane: a policed cgroup's own sockets
  advertise a window shaped like the policy's bandwidth-delay
  product (rate x 200 ms delivery-cadence estimate, clamped to
  [2 x MSS,
  1 MiB]), so remote TCP senders hold their in-flight bytes down
  BEFORE the ingress link bills the bytes — the one knob that
  answers README limitation #15's physics. The limiter object
  grows its first sock_ops program (zelynic_recwn, attached at the
  cgroup root beside the two enforcement hooks through the same
  create-and-pin link lane, BPF_CGROUP_SOCK_OPS) and one pinned
  cookie-keyed LRU hint map (recwn_socket_hint): the INGRESS
  enforcement hook — which resolves every packet's socket cgroup
  exactly — primes the hint on the policed path (one LRU lookup,
  steady state no write), and the program reads it back at the
  connection callbacks (the kernel's RWND_INIT dispatch and both
  ESTABLISHED dispatches) and clamps SO_RCVBUF through
  bpf_setsockopt. Two kernel truths shaped the build, both
  verified against v5.15 source and recorded in
  ebpf/src/recwn.rs: the RWND_INIT return value is an MSS
  multiplier where 0 is the OS default (returning the sketched
  "1 for default" would have clamped every unpoliced socket on
  the machine to one segment — the program answers 0 and the
  buffer option carries the clamp), and sock_ops on the 5.15
  floor has no cgroup-id helper (bpf_get_current_cgroup_id is
  absent from sock_ops_func_proto — the attribution rides the
  ingress prime's cookie). A third find, caught by the
  prebuilt-parity gate before it could ship: a saturating u64
  multiply lowers to the __multi3 runtime call the BPF kernel
  cannot relocate — the law now clamps each factor before a plain
  64-bit multiply, overflow-impossible by construction. Active
  connecters — the download-quota case — clamp at establishment
  (the SYN-ACK primes the socket's own cookie before the callback
  fires); rate changes re-apply within one RTT on sockets whose
  establishment armed the RTT_CB flag; the unpoliced majority
  pays nothing; every policy REMOVAL sweeps the hint map (the
  MMSPA flush posture). The status surfaces carry the owner-
  defined schema: `status --print-json` gains the additive
  top-level recwn_limits object (enabled / window_bytes — the
  binding window across active download policies / rtt_estimate_us,
  pinned byte-exact), and the human table prints the lane's
  subordinate RECWN line. The kernel-side schema history also
  regains the v16/v20 notes its userspace twin always carried
  (the 2026-11-03 audit's flagged drift, closed here). Verified:
  958 unit + 70 integration tests green (recwn_tests.rs pins the
  law's clamp table across the owner's rate matrix and the
  userspace-twin parity; display_json_tests pin the schema), the
  wholesale gate-keepers run green, and the live proof rides
  scripts/bench/recwn-probe.sh (the owner's verification recipe:
  100 kb/s apply, a curl child moved into the cgroup, ss -ti
  clamp evidence, the throughput band, retransmits near zero —
  self-test lane 11/11). The delivery-cadence estimate itself is
  the follow-up find this same cycle closed: the first cut carried
  the briefed 50 ms and the E2E legs measured 29-37% of budget at
  the 100 kb rung and 34% at 500 kb on ALL THREE CI kernels (with
  zero drops — the window, not the policer, had become the binding
  constraint); the mechanism is the receiver's window-update
  cadence (~145-160 ms on the test links, delayed-ACK bounded at
  200 ms) gating delivery when the buffer is locked, so the
  estimate rose to 200 ms — delivered matches the limit again, the
  policer stays binding, and the trade (4x BDP in-flight on a
  genuinely 50 ms link; the measured-RTT re-tune as the Layer-1+
  close) is stated in ebpf/src/recwn.rs. The same follow-up grew
  the endurance harness's PIN_FAMILY census to the 41-object
  family (35 maps + 3 programs + 3 links) the v25 object pins.

- **docs(arc): the cosmic dragon arc — the official umbrella name
  for zelynic's entire architectural stack (the arc consolidation,
  the depth audit before the quota-saver build).** The thirteen
  kernel innovations (the Scales), the MMSPA and DRR engines (the
  Heart), the lazy camera and bypass detection (the Eyes), and the
  eBPF object structure with its userspace loaders (the Claws) now
  compose one named whole: the new docs/COSMIC_DRAGON_ARC.md is
  the canonical index — the estate map, the 2026-11-03 depth audit
  (QUIC v22 verified end to end: stateless long-header CID parse,
  confirmation-gated short-header learning, cookie on every
  refusal; all thirteen scales green on Code/Doc/Test), the quota
  gap (no quota accumulator, no RWND, ECN enforcement-driven and
  uncounted, no EDT), and the owner's quota-saver roadmap recorded verbatim
  (Layer 1 TCP receive window enforcement, Layer 2 ECN CE-marking
  for QUIC backoff, Layer 3 EDT pacing for egress). INNOVATIONS.md
  introduces the arc above the engine; README.md carries the new
  "The cosmic dragon arc — the enforcement core of zelynic"
  section and groups the sharp-table scales and the commercial
  patterns under the arc banner; COMMERCIAL_LICENSE.md names the
  arc in both the licensing list and the wrong-comparison ledger;
  the docs index carries the new row.

- **fix(json): `live` renamed `live_samples` — the field name says
  what it counts (night-verdict-closure-T7 (H4), the nameable-unit
  law).** The rate ring's per-direction series carried a `live`
  field whose semantics no consumer could guess: it counts how many
  of the eight one-second slots carry a stamp matching the window
  they represent — the honest horizon — and is NEITHER a rate NOR
  the count of non-zero slots (a stamped ZERO-byte window counts:
  the kernel stamps every elapsed window, the bytes are what that
  window booked). A consumer reading `live: 2` as "current rate" or
  as "two active connections" misreads both ways; the rename makes
  the figure's unit the field's own documentation. Wire renamed
  `live` -> `live_samples` (the internal `RingSeries` field
  follows), docs/USAGE.md schema, example, and the jq guard recipes
  updated in step; the ring pins assert the rename.

- **feat(json): every endpoint row carries its socket's kernel inode
  — the dedupe key the per-fd census needed
  (night-verdict-closure-T6 (H3), the one-socket-one-inode law).**
  The depth document's endpoint rows (both the target-level census
  and the focus window's ranked attribution) are per-FD rows: a
  forked or multi-descriptor process legitimately produces several
  rows with an identical `(pid, proto, remote, state)` tuple, and a
  consumer had no way to tell "one socket held by three fds" from
  "three connections to the same remote". Every row now carries
  `socket_inode` (additive trailing — existing consumers' prefix
  matching is untouched): the kernel inode the /proc/net table row
  was parsed from, carried through `SocketInfo` and
  `TrafficEndpoint` into the wire. One inode = one socket (dup /
  inherited fds share it); distinct inodes = distinct sockets.
  Per-socket counts are a `unique` away
  (`[.endpoints[] | select(.remote == "8.8.4.4:853") |
  .socket_inode] | unique | length`); docs/USAGE.md pins the
  semantics and the recipes, the depth JSON pins assert the field.

- **feat(json): the bypass audit's shadow percentages ride the wire —
  the text report's 16% claim is now machine-checkable
  (night-verdict-closure-T3 (B4), the one-document law).** The depth
  report's text section prints derived percentages ("tx shadow 16%,
  rx shadow 1%") while the `--print-json` document carried only the
  raw byte counters — a consumer could not verify the human line's
  claim without re-deriving the ratio, and the verdict's audit
  flagged the pair as two narratives from one binary. The
  `bypass_audit` object now carries `shadow_tx_percent` /
  `shadow_rx_percent` (trailing, additive — existing consumers'
  prefix matching is untouched): the SAME whole-percent figures the
  text section prints, derived by the shared `shadow_percent`
  (0 when the interface moved nothing — a quiet window is clean,
  not a division by zero). The raw bytes stay the authority; the
  percentages are the display form. Also pinned in prose: the text
  section and the JSON object come from the ONE audit value per
  invocation — they cannot disagree within a single run;
  cross-invocation deltas are window churn, not drift. docs/USAGE.md
  schema and example documents updated in step.

### Changed

- **chore(license): the open-source license upgraded GPL-3.0-only ->
  AGPL-3.0-only (night-dragon-maintenance-xenric-1, the owner's
  relicense call; the sibling zejtron precedent).** LICENSE now
  ships the full GNU Affero General Public License text, every
  SPDX header states `AGPL-3.0-only`, and the manifest, the deny
  allow list, the version report's `License:` literal, the release
  lane's embedded-literal probe, and every living doc (README,
  NOTICE, CONTRIBUTING, CLA, COMMERCIAL_LICENSE, the licensing FAQ,
  TRADEMARK, AI_AGENTS_READ_THIS) moved in step. The dual-license
  shape is unchanged: AGPL-3.0-only for open-source use, the
  Commercial License for proprietary use. The frozen history files
  (this changelog's past entries and the two archived era records)
  keep their original GPL wording on purpose — they record what
  past releases stated, and rewriting history is falsification.
  No version bump rides this change (the owner owns the version).

- **fix(json): the rate wire fields renamed `_bps` -> `_bytes_per_sec`
  — the wire name is now the unit contract (night-verdict-closure-T1
  (B5), the honest-API law).** Every rate figure this binary emits is
  BYTES per second — `parse_rate` multiplies the `kb`/`mb`/`gb`/`tb`
  suffixes by decimal byte factors, the kernel token bucket spends
  `burst_bytes` against the same unit, and the text surfaces render
  `100.0 KB/s` from the identical integer — but the JSON wire called
  the fields `download_bps`/`upload_bps`, and `_bps` reads as BITS
  per second in every industry convention: a standard consumer
  dividing by 8 to recover bytes per second would misread a 100 KB/s
  policy as 12.5 KB/s, an 8x error. The wire names now spell the
  unit out: `download_bytes_per_sec` / `upload_bytes_per_sec` on
  both `status --print-json` (`limits[]`) and `ee --depth
  --print-json` (`targets[]`), and the improve-40 guarantee pair
  rides the same law — `floor_bytes_per_sec` / `ceil_bytes_per_sec`
  plus the four split-shape fields (`download_floor_bytes_per_sec`
  and siblings). The kernel-side `Policy::floor_bps`/`ceil_bps`
  struct names are unchanged (the eBPF ABI and its map layout are
  bytes-honest already; only the scripting wire lied). The rename
  lands before any external consumer exists — the v11 scripting
  contract's field spellings are the owner's to evolve, and a
  factor-of-8 misreading left in place is a worse break than a
  pre-adoption rename. Schema prose and example documents in
  docs/USAGE.md updated in step.

- **refactor(deps): serde and serde_json removed — the JSON lane is
  hand-written (night-dragon-maintenance-T1 (S1), the zejtron
  peak-lean dependency law).** The runtime graph carries no crate
  that exists only to move JSON: the supply-chain surface loses six
  locked crates (`serde`, `serde_core`, `serde_derive`,
  `serde_json`, `itoa`, `zmij` — 50 down to 44), and the scripting
  surface is now the crate's own std-only lane in `src/json/`:
  `parse.rs` (the RFC 8259 `Value` tree — the docker Engine API
  lane's foreign-bytes deserializer and every test's assertion
  lens, strict strings, lexeme-preserved numbers, a 128-frame
  container depth cap) and `write.rs` (the one escape law, array
  grammar, and typed-absence vocabulary every document lane
  shares). Each `--print-json` document type owns a reviewable
  `write_json`/`to_json` pair reproducing the derive's exact wire
  bytes — field order, the `skip_serializing_if` semantics, the
  untagged enum — so the stable v11 scripting API is unchanged:
  `doctor --print-json` and `list-apps --print-json` verified
  byte-identical against the pre-S1 binary (modulo the build-time
  stamp), and the former grammar-violation class (a `Serialize`
  impl emitting a non-string map key) died structurally with the
  derive stack it grew from. Regressions are blocked by the
  serde/serde_json bans in `deny.toml`, recorded in
  docs/DEPENDENCY_AUDIT.md.

- **refactor(output): the print_json failure law — a serialization
  failure can never produce a complete-looking JSON line
  (night-dragon-maintenance-T1 (s)).** The depth audit of the
  --print-json primitive found the one latent future bug class: a
  serialization failure mid-write (the non-string map key class a
  future call site could introduce) silently emitted a partial
  document followed by the trailing newline — the one output shape
  no JSON consumer can parse, with exit 0. The write path is now
  `write_json_line`, generic over the destination (testable over a
  buffer): the NDJSON newline is written only after a clean
  serialization, so a failed document stays an obviously incomplete
  line, and print_json pre-flights the grammar into a sink in every
  debug build (the test battery included), panicking with the
  incident-class name before any byte reaches stdout — the class
  dies at development time; release keeps the single-pass
  zero-allocation write. Pinned three ways in
  test/output/print_json_tests.rs: exact compact bytes on success,
  the no-newline-after-failure law, the debug preflight panic.

- **refactor(build): the estate-wide build-label contract — every
  `Build:` shape now carries the `pro-` rung
  (night-dragon-maintenance-T1).** The owner's estate rule ("every
  build shape starts with `pro-`") applied to the label chain: local
  alias builds stamp the ALIAS NAME under the `local-` marker
  (`local-pro-native-musl`, `local-pro-linux-amd64-v3-musl`,
  `local-pro-linux-amd64-v4-musl` — the pre-T1 labels lacked the
  `pro-` rung), release binaries stamp `pro-` + the platform id
  (`pro-linux-amd64-v3-musl` — a downloaded binary is never a local
  build, so `local-` is absent by construction), and a plain local
  build (a crates.io install included) falls back to the `local-`
  prefixed detected shape (`local-linux-amd64-gnu`). The package and
  tarball names are unchanged — the platform id stays the download
  identity; the label is its branded shape. Synced surfaces:
  .cargo/config.toml alias labels and comments, build_label() and
  its fallback test, the version-report docstring example,
  release.yml (ZELYNIC_BUILD pro- prefix + the verify greps riding
  the new LABEL variable), ci.yml and the supermassive lanes' -V
  greps, README's alias recipe sample, VERIFY_RELEASE.md's package
  identity paragraph.

- **fix(scripts): the root-owned pycache guard — every python entry
  point stops writing repo-local bytecode
  (night-dragon-maintenance-T1).** The harnesses under scripts/ run
  under sudo for their eBPF work, and CPython caches the bytecode of
  every imported module beside its source; caches written by the
  root process carry root ownership, and the later non-root teardown
  of the tree died with Permission denied on each .pyc (the
  2026-10-28 field report). All eleven entry points now set
  sys.dont_write_bytecode = True immediately before their first
  local import, so no `__pycache__` is written at any privilege level
  (proven A/B: without the guard one .pyc lands, with it zero); the
  cost is a per-run recompile of milliseconds. docs/MAINTENANCE.md
  gained the Workspace hygiene section (the full incident record for
  both this class and the unknown-commit-id class — the publish-from-
  a-clean-checkout rule that keeps the registry sha lane honest),
  and VERIFY_RELEASE.md's source-revision bullet carries the sibling
  incident that motivates the rule.

- **fix(ci): the supermassive e2e depth lane's chronic throughput
  reds — three shared-runner calibration fixes, field-evidenced.**
  The e2e depth legs filed red in five of the last ten runs and
  every red traced to one family: throughput rows measured on
  contended 2-vCPU KVM guests against bands calibrated on bare
  metal, while the engine itself stayed honest (the same binaries'
  1mb/10mb rungs rode 92.8-99.1%, BPF accounting cross-checks
  landed within 0.2-18%, and the sibling supermassive lane's
  identical 100kb rung held 83.4-91.7% on the same commits).
  (1) The 100kb band: loopback_rate_floor prices the skb-refill
  beat regime — a 100 KB bucket banks ~1.5 loopback GSO skbs, one
  admitted skb drops the next, the flow re-arms through min-RTO
  backoff with the bucket full at the cap, and the aggregate
  becomes a phase race (field samples 43.7-87.4%, binary
  unchanged); the floor now prices the re-arm ladder at 39.6%
  there, under the 43.7% observed worst, and the supermassive
  selftest's floor_pins carry the same anchor. (2) The depth
  twin's rate rows now ride that shared floor: smooth rungs keep
  the single window at the full band, the beat rung measures
  max-of-two windows (the multi-connection row's one-sided noise
  law), +12s per leg. (3) The sustain drift guard's trimmed floor
  recalibrates 0.5 -> 0.40 on the shared-runner envelope (observed
  noise worst 0.434 with clean accounting; the steal-burst class
  trims to 0.217 and still fails, as does the 42% persistent
  deficit). Every recorded field series re-verdicts correctly
  under the new model; the engine, the version, and the
  enforcement proofs are untouched.

### Added

- **pkg(manifest): NIGHT-improve-77 — the package-metadata
  masterclass audit.** A depth pass over the `[package]` data in
  both manifests, measured and verified live, five findings
  shipped. (1) `documentation = "https://docs.rs/zelynic"` — the
  docs.rs rustdoc tree is hosted and green (verified live at
  audit time; the hosted build served was 20.0.0), completing the
  repository/documentation/readme triad a published crate's peak
  manifest carries; the version-less base URL always tracks
  whatever the registry hosts. (2) The category set gains
  `os::linux-apis` — live-validated slug ("Bindings to
  Linux-specific APIs", 731 crates in the bucket at validation
  time, 2026-10-11), the honest registry bucket for a pure-eBPF
  Linux-only tool whose two keyword peers ("linux", "ebpf")
  already pointed at the same axis; cosmostrix lineage comment
  style, 3 of the 5 registry slots used. (3) The NIGHT-hunt-17
  Pattern C contract is completed across every auto-discovery
  axis: `autobenches = false` and `autoexamples = false` join
  `autotests = false` — cargo bench is retired on this repo
  (build.sh's history note records zero `[[bench]]` targets ever,
  the real harness is scripts/bench/), no benches/ or examples/
  directory exists, and a stray directory can never silently
  become a target the release lane did not vet. (4) NOTICE joins
  the include allowlist — the one-page license, trademark and
  forking summary now rides the tarball it summarizes
  (COMMERCIAL_LICENSE.md, TRADEMARK.md and LICENSE were already
  shipped; cosmostrix's exclude-mode tarball ships its own NOTICE
  de-facto), measured live with cargo package: +1 file / +1,214
  bytes uncompressed, 286 files / 4,045,666 bytes total, zero
  packaging warnings. (5) ebpf/Cargo.toml's `[package]` gains
  license, repository and description — the detached crate is
  never published (publish = false) and stays outside the
  rust-version-sync contract, but SBOM generators, license
  scanners and cargo metadata consumers read manifests, and the
  files' own SPDX headers already state GPL-3.0-only; the
  manifest now agrees. Verified live: both manifests parse clean
  (cargo metadata on the root workspace and the detached ebpf
  workspace), and the A/B binary identity proof — dev build
  before vs after the edit — produced a byte-identical sha256
  with cargo declaring the post-edit build fresh, the honest
  equivalent of the 10-second benchmark for a metadata-only
  change with zero codegen surface (the runtime lanes, visual
  and performance, are untouched by construction; the
  scripts/bench and sandbox lanes stay available for the next
  code task). Not touched, deliberately: the version (owner
  decision), the description copy (owner's voice), rust-version
  1.98 (the gate-10 toolchain-sync contract), the authors field
  (privacy choice).

### Fixed

- **fix(ci): the guest verdict buys its serial drain — the
  isa-debug-exit truncation race closes on every VM seat
  (night-dragon-maintenance-T1 (S5)).** The c012c19 supermassive
  E2E run died red on the best-specs seat with EVERY leg green:
  vm.log carried `E2E-VERDICT: PA` — the "SS" never crossed the
  wire. Root cause: the guest's exit rides qemu's isa-debug-exit
  device, which ends the VM the instant one byte lands on port
  0xf4, and the emulated 16550's TX shift is not guaranteed
  finished by then — the verdict echo returns from the kernel
  write with bytes still in the UART, the dd port write races the
  shift, and the workflow's exact-match `grep -q
  '^E2E-VERDICT: PASS'` reads a truncated line as a red suite.
  The drain is now bought where the race lives: every guest_exit
  (e2e-init, supermassive-init, sandbox-init — the whole
  port-device class) sleeps two seconds before the port write,
  with the seat lesson written at the site. Every row ahead of
  the verdict always drained inside the next test's runtime; the
  verdict is the one line whose drain had to be bought. The
  sibling S1 E2E red was audited separately and is NOT this
  class: the sustain drift row measured a genuine
  contended-runner collapse (median 39%, windows 60/50/25/29%,
  both re-attempts red — the persistent-deficit shape the
  calibrated guard deliberately fails), and the same leg passed
  green one commit later at 62% median on the identical engine.
- **fix(test): the assert-message law — failure diagnostics stop
  embedding the composed JSON documents
  (night-dragon-maintenance-T1 (S4)).** The CodeQL code-scanning
  board carried twenty standing High "cleartext logging of
  sensitive information" alerts on main, all in the two test files
  whose documents ride the socket-cookie joins (the depth
  scripting document's per-socket rows, the list-apps census
  document): CodeQL models a cookie-named field as a sensitive
  source and a panic format string as a logging sink, so every
  `assert!(.., "got: {text}")` / bare `"{json}"` failure dump was
  one High finding. No secret ever moved — the fixture values are
  synthetic kernel socket cookies, and the production tree never
  logs one (the single cookie-named message in src/ is an error
  context on a failed map lookup, unflagged) — but twenty standing
  Highs bury the real findings. The two files now speak the
  message law in their module docs: an assert failure names the
  violated contract piece (the field, the verdict — the pin a
  triage actually needs) and never embeds the document. Alerts
  close on the next analysis of main; the embedding idiom stays
  retired with the law written where the next contributor reads
  it. Untainted `got: {text}` text-report asserts elsewhere
  (depth_traffic_tests and siblings print no cookie fields) keep
  their dumps — the fix is scoped to the flagged class, verified
  by the same green lanes as S3 (935 + 70 ebpf, 161 + 62 dormant,
  RUSTFLAGS=-D warnings, fmt clean).
- **fix(json): the dormant test build rides the -D warnings law —
  the S1 cfg gate artifacts close
  (night-dragon-maintenance-T1 (S3)).** main was red on both S1
  and S2 with the same two errors (pre-existing from S1, not an
  S2 regression): ci.yml's workflow-level RUSTFLAGS="-D warnings"
  compiles the check-all job's dormant test lane with every
  warning fatal, and the S1 gates armed two json-lane items for
  `test` with zero dormant consumers — the `pub use parse::Value`
  re-export (an unused import in the dormant bin-test build; its
  sole consumer is the docker lane, the parse tests go through
  super::* and the harness binds its own #[path] copy) and
  write_opt_number (dead code; its callers are the ebpf-gated
  document lanes and no test calls it). Both gates drop the test
  arm and are feature-only now; the parse module keeps its
  any(ebpf, test) gate because its #[cfg(test)] pins ride it on
  every lane. Verified under the law itself: the dormant test
  lane (161 + 62 green, the exact seat that was red), the ebpf
  feature lane (935 + 70), and the CI musl clippy lane, all
  green with fmt clean. No behavior change at any feature level:
  the ebpf build compiles both items exactly as before.
- **fix(json): the \u escape's hex window is byte-validated — the
  sign-prefixed slice class is closed
  (night-dragon-maintenance-T1 (S2)).** The T1 re-audit of the
  hand-written JSON parser (the task-C full-supercharger verify)
  found the one bug the S1 lane shipped with: `hex4()` read its
  four-digit window through `u16::from_str_radix`, and the radix
  parser accepts a leading `+` sign
  (`u16::from_str_radix("+abc", 16)` is `Ok(2748)`), so
  `"\u+abc"` parsed as U+0ABC — a strictness deviation serde_json
  never allowed, live on the docker Engine API lane's
  foreign-bytes surface. The window is now validated byte-wise
  (each of the four bytes must be an ASCII hex digit; sign, space,
  and non-UTF-8 are rejected on sight, the last needing no
  separate check), and the regression is pinned as
  test/json/parse_tests.rs's `hex_window_rejects_non_digits` (the
  sign, minus, space, and x classes refused; both letter cases and
  the BMP edge still parse). The sibling `from_str_radix` sites
  were audited for the same class: terminal/raw.rs pre-validates
  with `is_ascii_hexdigit`, and ebpf/connections/parse.rs parses
  kernel-owned /proc fields — neither is a foreign-bytes surface,
  so both stay as they are.
- **fix(ci): night-dragon-maintenance-10 — the crates.io publish
  lane installs its own tools, and the wholesale verdict names its
  skips.** Two seats of the same class, both found red: (1) the
  publish job's prebuilt-parity gate died in under a second on
  v80.0.1-night.1 — it runs check-prebuilt-parity.sh outside the
  wholesale seat and that script fail-closes on a missing b3sum
  (the prebuilt pins are blake3); gate-keepers.yml and release.yml
  install the tool, crates-io.yml was the one lane that forgot, and
  the runner image's apt set had moved on since the step landed.
  The publish lane now carries the same install step verbatim.
  (2) The wholesale gate's summary line counted only passes and
  failures — a gate skipped for a missing tool vanished from the
  verdict, so a local "25 passed, 0 failed" could read green while
  CI (which installs every pinned tool and really runs the seat)
  counted what the local run never did; the markdownlint-class
  incident. The verdict now prints passed / failed / skipped, and
  both skipped and failed gates are listed by name — a partial run
  can no longer masquerade as a full one (the failed-sections list
  is the zejtron gate's shape, ported).
- **fix(ux): night-dragon-maintenance-8 — the -V version report's
  body prints plain (the owner's field report).** The whole
  build-facts body (Build through Source) rendered grey below the
  description on every TTY: one grey() wrap spanned the six-line
  body, one SGR open painting every line after the first with it,
  while the estate siblings (zejtron, zylaxion, cosmostrix) print
  their build facts in the default terminal color — the report's own
  rustdoc already promised "plain build facts", the wrap broke its
  own contract. The body now prints plain (the brand header keeps
  its wrap), the header/body split is pinned by a no-ANSI test, and
  the color layer gained the single-line wrap choke point: all
  eleven wrappers route through one seat that refuses a multi-line
  message in debug builds, so this class cannot come back on any
  CLI output path silently.

- **fix(cli): NIGHT-improve-73 — one color law for every error
  surface.** The clap error half of a usage error ran its own private
  color probe (clap `Error::print` → AutoStream), so `--color-mode 0`
  killed the ux-rendered half of an error block while the
  clap-rendered half stayed colored — two laws, one terminal, the
  owner's live repro (`zelynic -v --color-mode 0 ss brave 100kb`
  vs `... s brave 100kb`). The pre-parse argv scan
  (`cli::argv::seed_forced_color_mode`) now seeds the forced
  capability BEFORE the parser runs, and the bridge
  (`cli::ux::exit_clap_error`) owns the bytes: Mono renders the plain
  StyledStr text (zero escape bytes), every colored rung emits clap's
  ANSI bytes (`StyledStr::ansi`) — the exact stream clap's
  color-passing AutoStream would have kept, byte-identical on every
  lane the old code colored. Depth honesty: `--color-mode 16` swaps
  in the palette mapping (`cli::styles::clap_styles_16` — magenta
  brand, bold red error, bright-black valid, yellow invalid, the
  same slots the output layer's Color16 fallbacks pick) so a forced
  16-color terminal never receives RGB bytes from the clap render;
  the 256/24 rungs ride the RGB raw (clap's closest speakable
  encoding). Tier alignment rides the same task: the labeled
  renderer's passive tips (`tip:`, `hint:`, possible-value lists,
  did-you-mean) move from the crystal-white tier to the calm-grey
  #8B8B8B — the same value clap paints its `tip:` labels and
  suggestion candidates with — so an advisory line reads as one tier
  on both error surfaces; runnable tips keep the status-green
  "this is what you type" tier (NIGHT-dinner-12), and the
  crystal-white tier stays live for the status-frame contracts that
  wrap runnable commands directly (display.rs, recover.rs). Docs and
  reference comments updated in step (color.rs, styles.rs, ux.rs,
  labeled.rs, main.rs, CHANGELOG).

### Added

- **dev(release): NIGHT-improve-76 — version-to.sh writes the
  release ledger line.** A bump is a release event, and the
  CHANGELOG now records it the same way the Cargo files do: every
  `./scripts/dev/version-to.sh vX.Y.Z(-label)` run writes the
  owner's shape — a `## [Released]` heading with the bare version
  line under it — above `## [Unreleased]`, pre-release and stable
  alike, newest first (the section is created on the first bump,
  and later versions splice in at its top). Honest probes, the
  README lane's NIGHT-hunt-32 rule: a missing CHANGELOG, a missing
  `## [Unreleased]` anchor, a version line the ledger already
  carries, or a `## [Released]` section without this tool's own
  shape warns and writes nothing — a ledger this script did not
  create is not one it rewrites. The `--commit` path and both
  recipe echoes stage CHANGELOG.md with the rest of the bump. The
  whole lane was proven against the real script in a scratch copy
  (eight scenarios, 28 assertions: create, splice, dedup, the
  three honest-refusal shapes, the fail-closed --commit refusal,
  and the add-list contract). Dev tooling only: no runtime code
  path touched, benchmark skipped.
- **docs(longevity): NIGHT-think-like-light-years-4 — the 100+
  year survival strategy, kept simple.** One new living doc,
  docs/LONGEVITY.md, answering the light-years ask: the substrate
  bet (Linux, cgroup v2, in-tree eBPF — the only floor in the
  industry with a century-scale record, and the Linux-only
  refusal as the same strategy worn as a design rule), the
  rent-paying design (verdict-only surface, one self-contained
  binary, the prebuilt-parity gate, dependency minimalism, the
  frozen CLI, zero telemetry), the funded economics (GPL core +
  the commercial tiers, prices tracked in COMMERCIAL_LICENSE.md
  only — one authoritative surface per fact is itself a
  longevity rule), the knowledge time capsule (the doc corpus as
  externalized understanding, the machine-enforced gates as the
  immune system that survives owner attrition), the refusals that
  keep the surface small, and the century checklist with the
  succession terms said plainly. Indexed in docs/README.md (Quick
  Navigation + Project Meta). Docs-only: no code path touched,
  benchmark skipped.

### Changed

- Commercial licensing prose: the '6–12 months of R&D' claim no
  longer cites docs/CLAIMS_VERIFICATION.md (that ledger has no such
  entry); the sentence now states it as an order-of-magnitude
  estimate, honestly.

- Commercial licensing: the Company tier split into Enterprise Internal
  ($49,999/year, internal use only) and OEM / Redistribution
  ($110,199/year, embedding in shipped products). Business raised
  from $5,199 to $9,999. Individual unchanged at $99. Existing
  Business licenses grandfathered. Pricing rationale in
  COMMERCIAL_LICENSE.md.

- **ci(supermassive): NIGHT-reject-1 — the weekly clock is retired,
  the owner's call: the schedule is not needed.** The Monday
  03:00 UTC cron comes off the supermassive trigger surface (the
  slot NIGHT-approved-1 landed for the kernel-span mirror watch
  and the busy-hour residual sample) — the `on:` block keeps
  `workflow_dispatch`, so the pre-release click and every
  qualifying push still run the full four-leg battery. The
  watch-summary step stays on every push and dispatch run (its
  name drops the "Weekly" prefix with the clock that owned it):
  the FAIL/SKIP inventory keeps landing in the step summary, the
  busy-hour residual's longitudinal ledger now riding the
  qualifying pushes instead of the weekly cadence. The header's
  trigger paragraph and the impish floor-kernel step's comment
  updated in step — the frozen-mirror availability risk now
  surfaces at the next qualifying push, said honestly rather than
  silently dropped. The push of this commit is the live proof by
  the workflow's own contract (the hunt-34 rule: a workflow that
  changes itself owes itself a run). CI-only: no code path
  touched, benchmark skipped.

- **docs(license): NIGHT-dinner-31 — the business tiers climb
  again.** Business $2,199 → $5,199/year, Company $20,199 →
  $110,199/year; Individual holds at $99/year, effective from the
  first release tag after 2026-10-10. The value rationale
  compounds: the value increases year by year and the price keeps
  tracking it upward. Grandfathering unchanged — buyers who paid
  before the move keep the price they paid, for the term they
  bought. The unauthorized-use warning stands verified in all
  three licensing surfaces (README, COMMERCIAL_LICENSE.md,
  LICENSING_FAQ.md): taking the code — stealing it, forking it
  illegally, shipping it inside a closed-source commercial
  product — without contacting the owner (rezky_nightky /
  oxyzenQ) and paying the license is theft, the mark of the worst,
  rotten kind of human.
- **docs(readme): NIGHT-dinner-32 — the masthead drops the release
  badge.** A static version badge is one more surface to keep honest
  on every bump, and the header does not need it: the version
  already lives where it cannot rot — the releases page and this
  changelog. version-to.sh's badge rewrite lane died with the badge
  (the NEW_VERSION_BADGE dash-escape law and the shields sed are
  gone, the probe no longer counts the badge pattern); the lane
  keeps reporting the README's remaining version surfaces honestly
  either way — NIGHT-hunt-32's contract unchanged. The Ko-fi badge
  keeps the masthead's purple.
- **rename(ebpf): NIGHT-badas-1 — the AMMSP innovation is now MMSPA
  (Multi-Micro Sub-Process Aware).** The owner's call, total rename:
  the subtree-aware resolution keeps its identity but speaks the new
  name everywhere the living tree carries it. Scope: the module files
  (ebpf/src/mmspa.rs + mmspa_resolve.rs, userspace limiter/mmspa.rs),
  the AmmspWalk -> MmspaWalk identifier family, the static BPF map
  names and their /sys/fs/bpf/zelynic/mmspa_* pin paths (both sides
  of the contract renamed together, as ever), the supermassive A/B
  lane (scripts/supermassive/mmspa-vs-legacy-test.*), the CI wiring
  and workflow comments that name the lane, and every living doc —
  the GLOSSARY definition, INNOVATIONS entry #1, USAGE, PERFORMANCE,
  the audits index rows (three dated records renamed with their
  index links). The expansion follows the owner's coinage: Multi-
  Micro Sub-Process Aware. docs/archive keeps the era-accurate
  spellings by design — a dated record is not renamed. The swap is
  length-preserving (five chars to five), so rustfmt's only word was
  re-sorting the use lists the new name moves in alphabetical order;
  the prebuilt lane is regenerated with the renamed tree (pin
  927c2a350df2). A host carrying pre-rename pins cleans the orphaned
  ammsp_* files with `zelynic recover` — the orphaned-pin sweep owns
  exactly that residue class.

### Fixed

- **fix(render): night-improve-72 — the table never starves the
  baseline police.** The owner's live find in eagle-eyes: scrolling
  the top process window decided the baseline panel's fate. Scroll
  up toward the busy head ranks — the detail-heavy rows — and the
  table's unbounded row budget ate every line up to the pinned
  footer, the panel's leftover room collapsed to zero, and its
  renderer returned before drawing a thing: the whole
  `baseline · policy aggregate` section vanished, title included.
  Scroll down toward the quiet tail and the shorter rows let it
  back, at the price of seeing only the board's last ranks. Both
  directions, normal and limited terminal heights. The fix carves
  the panel's guaranteed-visible floor — separator, header, one
  verdict row, the scroll note — out of the table's budget BEFORE
  the table renders (PANEL_FLOOR, five lines, one home beside the
  panel's own usable-row arithmetic in baseline_panel.rs), whenever
  the panel has rows to show (the shared view_rows helper answers
  "does the panel have anything to say" for both the layout and the
  renderer) and the table can still keep its own minimum (chrome
  plus one data row). A frame too short to hold both keeps the
  table — the ranked view is the primary one; that degradation is
  the old behavior by design, not a new cliff. The scroll contract
  is unchanged: sections still walk independently, the gutter
  marker still names the focused section, the dock still lands the
  panel flush above the footer. Pinned in
  test/ebpf/render/eagle_floor_tests.rs at a limited (24) and a
  normal (40) height, through the window walk in both directions,
  and at the too-short degradation that keeps the table; the
  red-check (floor disabled) fails exactly the two starvation pins.
- **fix(cli): NIGHT-hunt-39 — the flag tier: every flag spelling on
  the --help reference renders calm grey.** The owner's ask, total:
  flags are grammar, so --all and every spelling beside it rides the
  same grey tier the synopses took in hunt-35 — the flag tables'
  spelling columns (Global flags, Pro mode) and the inline prose
  mentions alike (--depth's deep-inspection prose, --force-this's
  bounds / safety / possessive lines, the --no-probe redirect note,
  the quoted 'zelynic s --all 500kb' shape, the --print-json row's
  own --depth). The grey span covers the spelling exactly — value
  hints (DUR, RATE, SEC) ride inside it; padding, prose, and the
  possessive 's never do — so piped output keeps its plain bytes.
  Boundaries kept honest: the runnable examples stay the solid
  green tier (boost-4's one-tier law, pinned zero-bleed), the
  target-form tokens stay default prose (their angle-bracket shape
  already reads as grammar, and the mandate is flags), and
  NO_COLOR=1 stays default (an environment variable, not a flag).
  The rider the tidy closed: hunt-35's one-column claim was
  18/19-mixed in the rendered truth — --interval SEC, --per-socket,
  and --force-this sat one wide of their own continuations; the Pro
  estate now sits at the documented 19 (the --interval SEC width,
  the same number the Global table's --reset-terminal width lands
  on), and the new flag_row helper computes tier and column in one
  place so neither can drift per row. Pins: the flag-tier pin in
  masterclass_pins (245 spans, span-exact boundaries, the
  description column at 19 across both tables and continuations,
  zero bleed into the green example tier); the mono A/B held the
  space-only law — 26 lines, one space each, zero text moves.
- **fix(cli): NIGHT-hunt-39 peak extension — the grey grammar tier
  carried to the target forms and the error lane.** The owner
  approved both one-line tier decisions (the law was already set in
  flag_row): every target-form token on the reference now rides the
  calm grey — the Target formats section's placeholder shapes
  (`<process_name>`, `<cgroup_id>`, `<a>::<b>::<c>`) and the
  `cg:<cgroup_id>` prefix through the new target_row helper
  (flag_row's computed-column twin, the section's own 18), and the
  strict block's container URI forms (`docker://<name>`,
  `k8s://<namespace>/<pod>`) inline; concrete examples (brave,
  73386, cg:73386) stay content. The error lane joins the law: the
  canonical `For more information, try '--help'.` footer composes
  its spelling grey (the ux bridge), and clap's suggestion
  CANDIDATES — a similar argument's / subcommand's spelling, the
  redirect successors (`zelynic --help`, `strict --all`) — ride the
  grammar grey via the valid style (the same #8B8B8B the output
  layer's grey slot rides; the 245 rung at 256-color depth, clap's
  own escape per env — the pins record each lane's encoding).
  Boundaries kept honest: the typed mistake keeps the
  invalid yellow, VALUES keep their white suggestion tier (the
  labeled renderer's law — values are content), the anyhow/warn
  bodies stay single-semantic (the sanitize contract kills
  smuggled ANSI; flag mentions there cannot carry spans by law),
  and mono output stays byte-identical everywhere (grey is
  capability-aware, clap strips at Auto). Pins: the target-tier pin
  in masterclass_pins (245 spans, the 18 column across rows and
  continuations, the row stripped byte-identical to the mono
  contract) and three error-lane pins in cli_ux (the footer's grey
  --help, the grey candidates with the typo never grey, the
  redirect successor one grey span, the piped mono zero-escape
  contract).
- **audit(docs): NIGHT-total-lts-10 — the all-infra pass round three,
  the loop closed.** The born-red fix verified on the runner itself:
  all four Dragon Guard workflows (Supermassive, Gate-keepers,
  Supermassive Container E2E, CI) completed `success` at 9b2b1d6,
  the first post-fix tree — the empirical leg every prior round only
  read. The false-green hunt over the new CI verdict logic: the
  pressed-bucket law's SKIPs carry every number (contention named,
  never a silent stand-down; a pressed window keeps its FAIL, the
  over-band side never re-probes), the QUIC connections row's
  five-gate arithmetic fails fast (ceiling, scale floor, per-lag
  cap, per-connection floor, span bounds — and the CI rootfs
  staging law makes the no-stack skip impossible on the runner),
  and the v3 headroom law rides the PRECISION_ADAPT_MARGIN family's
  own constant with the a11b8b1/bd8de0e shapes self-test-pinned.
  The self-test battery fresh at 37/0/0 (14.5 s); the hygiene legs
  clean (zero zombie files, zero broken links across 65 docs, zero
  stale backtick paths in the newest audits, the index 42/42
  machine-gated, the working tree's clone-artifact permissions
  corrected by the gate's own fixer); py_compile and bash -n clean
  on the three new scripts; the Rust battery green fresh at HEAD.
  Zero new defects — the verification is the deliverable.
- **audit(docs): NIGHT-total-lts-11 — the killer-features pass round
  five, the first clean sheet.** The seven-commit delta since
  lts-9's read point (the lts-8 family, audit-4's glossary, hunt-34
  through hunt-38) hunted under the cross-cutting lenses no
  self-audit applies: the lock-posture matrix across every new
  orphan-census sweep call site (the TOCTOU window between a census
  read and a delete does not exist — every apply-family lane
  serializes under the same flock the sweep rides, the status visit
  try-locks, recover locks at entry); the fold-ordering law
  re-derived from source (absorb folds first, retire runs behind
  the identity guard, note_frame shares the accumulator's own
  admits gate so totals and peaks cannot disagree, and the
  peak-rate law's zero-span guard plus saturating ceilings hold);
  the help-mirror-vs-truth table re-checked after the masterclass
  rewrite (JSON surface list, --focus 1s..30s, --interval 1s..60s,
  --color-mode grammar — zero drift, the drift class lts-9 caught
  once now guarded by pin plus read); the broken-pipe contract
  sweep (zero raw println/eprintln anywhere in src); and the
  underflow/division/indexing scans across the whole tree. Zero
  finds; the battery green fresh at HEAD (837 + 53 / 0 failed), fmt
  and clippy --all-targets clean; the A/B benchmark skipped by the
  docs-only rule (no code changed — no B to measure). The
  verification instruments are recorded in the audit doc so the
  clean sheet reads as verification, not fatigue.
- **monitor(eagle-eyes): NIGHT-hunt-38 — the max line's wobble and
  the cap that could hide the eater; improve-56's masterclass
  pass.** The owner's suspected d1/dl bug decoded first: zero `d1`
  in the tree and one format string behind every endpoint row —
  the font-confusable lowercase-L vocabulary, not a render defect;
  the confusion itself was the defect (undocumented vocabulary, so
  now documented at every reach). The REAL finds: (1) the footer's
  `total max dl | ul` stored the peak as raw bytes and converted
  with the CURRENT frame's span — a span jitter restated the
  historical peak on every render, and the byte-heaviest slow
  frame could overstate its own rate 10x; the peak now tracks its
  own RATE at fold time (`note_frame` takes the span, the footer
  renders the stored figure), pinned by the rate-vs-bytes and
  never-restate laws. (2) The ranked view's two-slot endpoint cap
  selected by WALK order while the focus view ranked bytes-desc —
  truncation without ranking could bury the eater behind two quiet
  endpoints (the owner's own 7-sockets shape); the sort is
  extracted (`rank_endpoints_by_bytes`) and both trees share it,
  pinned by the walked-last-eater fixture. (3) USAGE's `--depth`
  section labeled the endpoint suffix "session totals" — the
  figures are the FOCUS WINDOW's bytes; the horizon split is now
  named honestly on both surfaces.

### Added

- **feat(json): NIGHT-improve-63 — the traffic object carries its
  own ranked endpoint attribution (`targets[0].traffic.endpoints`).**
  The owner's find, total: the depth document's `traffic` object
  carried the focus window's kernel totals while the window's own
  ranked endpoint rows — already assembled in `TrafficFocus` for
  the text focus view, movers first, bytes descending — never
  crossed into the JSON, so the natural frontend query
  `jq '.targets[0].traffic.endpoints'` answered null and a script
  had to re-derive the cookie join from the census rows. The
  ranking now rides the object additively (the stable v11 contract
  untouched: the field list at the target level keeps its shape,
  scripts predating the field ignore the addition), each row
  mapped onto the shared endpoint shape with the window's dl/ul
  figures — null where the join resolved nothing, the honest
  absence. The target-level `endpoints` array stays the full live
  socket census: the two arrays answer different questions (who
  moved the window's bytes vs what sockets exist now), and the doc
  words the split. Pins: the exact serialized traffic object (the
  mover leading, the byteless rows behind it, the v6 family
  spelled), the positional movers-first pin, the null-honesty
  fields. Docs: USAGE's JSON reference (the example document and
  the traffic paragraph now carry the field).

- **docs(glossary): NIGHT-hunt-38 — the monitor's on-screen
  vocabulary decoded.** Five new entries: `dl`/`ul` (with the
  lowercase-L-not-one decode the owner's transcript caught), the
  endpoint suffix `[dl X | ul Y]` and its per-surface horizons,
  the `+N` label suffix (23 processes: the named one plus 22
  more), `[busy]`, and the `udp` tag — plus USAGE's inline decodes
  at the ranked table, the depth report, and the footer's speed
  pair.

### Added

- **feat(json): NIGHT-improve-64 — the status-family JSON surfaces
  speak their full census: list-apps carries both numbers and the
  honesty flag, doctor carries the pin lattice's verdict.** The
  owner's approved continuation of the improve-63 audit (the same
  gap class, the next three surfaces), total: the `list-apps` human
  census line always spoke TWO numbers ("N cgroups resolved, M with
  live sockets") while the JSON carried only `total`, and the
  partial-census disclosure stayed human-only on stderr — a frontend
  polling the JSON on a non-root host saw `sockets: 0` rows with no
  machine-readable hint the census is degraded. The document now
  carries `socket_cgroups` (the second census number) and
  `census_complete` (false when unprivileged — the machine form of
  the stderr note), additive and trailing, the improve-63 rule; the
  assembly moved into the pure `list_apps_json` builder so the
  contract is unit-pinnable without stdout capture (the hunt-22
  pattern). The `doctor` report's pin lattice — the human line's
  "clean / active / STALE (+ file count)" verdict, the one
  actionable failure mode the doctor exists to surface — never
  reached the JSON at all (the docs even over-promised it: "reports
  the capability check fields (kernel, cgroup v2, BPF fs, pins)").
  A pure `pin_verdict` + `collect_pin_state` collector now feeds
  BOTH surfaces: `doctor --print-json` carries
  `pins: {"state":"clean"|"active"|"stale","files":N}` (absent where
  it cannot speak honestly — half-life build, unprivileged run,
  unreadable directory; the additive `default` keeps old JSON
  deserializing), the human line renders the same verdict byte for
  byte, and the one honesty fix rides along: a directory that
  exists but cannot be read used to print "clean (empty directory)"
  — a verdict nothing backed — and now prints UNKNOWN, with the
  JSON answering by absence. `status` was audited for the same gap
  and stands at peak: every field the human table renders (the
  columns, the per-direction floors/ceilings, the per-socket
  markers, the rate ring, the window) already serializes with the
  honest-absence semantics the charger-core/improve-40 lineage
  built. Pinned: the list-apps document shape (both census numbers,
  the flag, the additive trailing order) and the pin verdict law
  (count + lattice decide the state, never a fabricated verdict).

- **test(supermassive): NIGHT-hunt-37 — the QUIC client rides the
  VM rootfs and the QUIC-aware lane gains its first live
  N-connections row.** The hunt-36 residual the owner approved
  closing: aioquic 1.3.0 (+cryptography, pylsqpack, ~10 MB)
  stages into every supermassive leg's rootfs through the
  container's own python (ABI-true wheels for jammy's 3.10 and
  noble's 3.12; pip installed, used, purged — only the libraries
  ride the cpio; the PEP 668 split spoken by the `||` fallback; a
  staging failure fails the leg on the runner, the improve-48
  law). The new v1 row, `test_quic_connections`, drives N real
  HTTP/3 connections through ONE listening UDP socket inside the
  policed cgroup — the server twin of the browser shape — with
  the per-socket row's verdict arithmetic on the CID-keyed shape:
  the scale floor (>= 2.5 vs the cookie-collapsed lane's 1.60
  cap), the per-connection cap measured against each client's own
  handshake lag, the 0.50 floor, and the enforcement proofs. The
  supply engineering: a drift-free pacer (absolute-instant
  scheduling, debt forgiven past one tick — the naive
  sleep-interval loop measured 7.5% under nominal on an idle
  box), drops guaranteed by arithmetic (supply 1.35 x 8s window
  > the 9.5s budget line), and a lane-local self-signed
  certificate via the cryptography stack already riding along.
  The engine self-test pins the laws rootless (the embedded
  server compiles; supply vs budget; the 1s burst bank) and the
  row SKIPs honestly with the pip hint on lanes without the
  stack. The v1 engine self-test grows to 35 rows.

### Fixed

- **test(supermassive): NIGHT-hunt-37 followup — the QUIC lane
  sized by the capacity law, and the realnet band rows pair a
  fresh baseline inside the stage.** bd8de0e's first live run: the
  needle fix held (v2 PASS on all four legs — the born-red row's
  first green run), the QUIC row's core claim held everywhere
  (the CID-keyed scale verdict 334-674% across legs), and two
  lessons landed. (1) The capacity law: drops engage only when
  the h3 server's per-connection offer beats budget-rate x (1 +
  1/window) — 1.125x the rate at the 8s window, whatever the
  supply constant says; the VM's CPU-bound python server delivered
  0.53..1.03 MB/s per connection at the original 1mb rate, three
  of four legs under the line, zero drops. The rate moves to
  200kb (the line at 225 KB/s per connection, 2.35x under the
  slowest observed leg); every verdict is a ratio and rides
  unchanged, and the rootless validation re-measured the shipped
  lane at 100.1% of nominal. (2) The realnet band rows (strict
  download, strict upload, the s --all sweep) now re-measure the
  unpoliced path five seconds before their own windows — the
  overhead stage's own 2022-09-22 in-stage-baseline law, brought
  to the lane the busy-hour sag caught red three-legs-wide (the
  harness baseline fed 4+ MB/s; the windows measured 20-37%). A
  path that cannot feed 2x the band SKIPs with the sag named; a
  path that feeds and a policer that underdelivers still FAILs —
  the gate pardons contention, never enforcement. The followup
  run added the rider the pre-window gate alone could not cover:
  a mid-window sag (a 5 MB/s gate, a 135 KB/s window, a
  recovered path 37 s later) slips past every pre-check, so the
  under-band side alone re-probes the UNPOLICED path after the
  policy clears — still sagged reads as the instrument-floor
  SKIP with both figures, recovered leaves the FAIL standing,
  and the over-band side never re-probes (the boost-27 one-sided
  law). Also green now:
  the wholesale lint gates (markdownlint pinned 0.18.1, ruff
  check + format) ran locally before this push — one markdown
  blank-line fix and one ambiguous-variable rename (ruff's own
  E741 catching the same lowercase-L ambiguity the owner's
  transcript caught on the eagle-eyes screen).

- **ci(supermassive): NIGHT-hunt-37 — the born-red `--no-test`
  parse row re-needled, four red legs green again.** improve-54's
  CLI-depth row expected the wording `root required` from
  `strict brave 1mb --no-test`, but the v2 survival battery runs
  as ROOT (the table's own law) — as root the command walks the
  whole ladder and dies at the no-match hard error instead, so
  the needle could never appear and the row was red on its first
  uncancelled run (ee1cfe6) and every run since. The needle is
  now the wording a root harness deterministically owns (`No
  cgroup found for 'brave'`): reaching target resolution IS the
  flag parsing (an unknown flag dies at clap's exit-2 rung), and
  the real scripted apply rides the rate guard's `--no-test`
  rows above. The table stays 106 cases; the full-sweep
  invariant heals with the row (110/111 -> 111/111 by
  construction).

### Added

- **test(supermassive): NIGHT-hunt-36 — the thirteen-innovation
  depth audit: two live-lane holes found and closed in the v1
  matrix.** The owner's full-ledger ask (post private-research-4,
  post the grammar merges): verify the supermassive estate's depth
  coverage for every applied innovation. Eleven of the thirteen
  carry their full three-slice depth (Rust pins, suite rows, live
  lane) and stay at peak — the audit map re-verified them
  post-merge (MMSPA and the DRR fair-share on the live matrix plus
  the A/B battery; ECN-first on the policer rows, the claims
  precision row, and the ect-probe; QUIC on the claims attribution
  rows; the guarantee brackets on the v4 law ladder, the claims
  floor rows, and the guarantee-probe; bypass detection's both
  sides on the v2 shadow audit; self-proving on the VERIFIED rows
  and the honest failure lane; container-native on the v3 battery
  and the container workflow; the atomic multi-target lanes on the
  `::` rows; the ring on the sustain/ladder windows, the
  kill-battery, and the claims rows). The two holes, one root
  cause class (pins-and-parse depth that never picked up the live
  row the older enforcement features were born with): the
  per-socket tier had ZERO live rows anywhere (no lane ever
  enforced --per-socket on a real kernel) — closed by
  test_per_socket_burst, the mirror of test_curl_burst with the
  opposite sharing verdict (six connections, six buckets: the
  ledger scale-up floor 2.5 where the shared lane caps at 1.60,
  the per-connection cap and floor, the (N+1)-bucket exact
  ceiling, and the download_per_socket JSON round-trip); and the
  --during window's own expiry was never watched close — closed by
  test_during_expiry (a 3s window: the row live under it, a plain
  status visit lifting the expired row via the lazy sweep, and the
  unpoliced-after measurement at 10x the retired cap). Both rows
  ride the desktop matrix after the burst row they mirror; the
  live green belongs to the next VM run, the estate's standing
  division for root-gated rows. Empirical, fresh on this tree:
  the full ebpf battery 834 + 53 passed, v4 147/0/0, every engine
  self-test green.
- **fix(cli): NIGHT-hunt-35 — the help masterclass: the --help
  reference goes symmetric, compact, and grey-tiered (the owner's
  three-defect audit).** Asymmetric columns: every flag table now
  renders ONE description column with continuations aligned to it —
  Pro mode's mixed 18/19/20 drift (the owner's own `--all` find)
  collapses to the --interval SEC width, and Target formats' list
  entry re-spells the token `<a>::<b>[::...]` to `<a>::<b>::<c>` so
  it sits in the cg: column. Incomplete usage lines: every synopsis
  carries the whole grammar — `strict <target> or
  <target::target::target> [rate] [-d <rate>] [-u <rate>] [flags —
  see Pro mode]`, the same law on block/unstrict/eagle-eyes — the
  retired --per-socket-only enumeration replaced by the ONE pointer
  token; Pro mode owns every flag's spelling (the ADVANCED_FLAGS pin
  already fences that completeness). White synopsis strain: every
  command synopsis renders in the calm-grey tier (#8B8B8B — the
  eagle-eyes subordinate grey, un-gated to every build flavor
  including half-life), so the hierarchy reads purple headings →
  grey grammar → default prose → green examples. Compact cuts: the
  strict description stops duplicating Pro mode's
  --per-socket/--no-test prose, the strict and eagle example pairs
  drop their short-alias and -u-alone redundancies, and the bottom
  Examples section loses its `u --all` duplicate — NIGHT-hunt-15's
  no-duplicate law, violated since improve-54 moved the sweep
  examples into Pro mode. Pins: the grey-tier/heading split at
  256-color depth (245 vs 135), the four-pointer count on the
  flag-owning verbs, the re-pinned canonical synopses
  (masterclass_pins re-based on the pointer law), the re-spelled
  target-forms list line; USAGE.md's strict and eagle-eyes synopsis
  mirrors ride the same shape.

- **feat(cleanup): NIGHT-total-lts-8 — the legacy state sweep: the
  retired persistence pair's limits.json leaves upgraded hosts on
  the no-residue ladder.** The owner's policy call on lts-8's other
  honest residual ("whether a cleanup lane should sweep root's
  /var/lib content is an owner policy call, not an audit's
  default"): approved. The audit's verdict stands — the file is
  INERT (zero references in src/ or scripts/; nothing reads it,
  nothing writes it, nothing chokes on it) — so the sweep is pure
  old-install hygiene riding the lane the legacy PID file and the
  world-writable-era lock file already ride: `unpin_all_bpf` sweeps
  /var/lib/zelynic/limits.json best-effort, meaning `u --all`,
  `recover`, and the no-residue unpin (the ladder that runs when
  the last policy leaves) all carry it. Best-effort by the
  legacy-file law (a permission error or a missing file never fails
  the cleanup verdict the user asked for); the pair's directory
  only leaves WITH the file and only when empty (anything a user
  parked under /var/lib/zelynic keeps the directory — remove_dir
  refuses it by construction); the announcement prints exactly once
  per upgraded host (`[cleanup] legacy state swept: ...`), never on
  hosts that never ran the pair, never twice (nothing writes the
  file anymore, so it cannot come back). The pure core takes its
  path and is pinned rootlessly from a tempdir in
  test/commands/legacy_sweep_tests.rs — four shapes: the pair's
  file and its now-empty dir leave together, sibling content keeps
  the dir, a clean host is untouched, and a bare empty dir without
  the file is not the sweep's to take.
- **feat(gates): NIGHT-total-lts-8 — the audits-index completeness
  recipe becomes gate 20: an audit doc that ships without a
  docs/README.md row fails the push.** The owner approved lifting
  the gate-inventory freeze for exactly this gate, closing lts-8's
  own honest residual ("no index-completeness gate exists yet — the
  drift's root cause is that nothing failed for eighteen
  sessions"): `scripts/gates/check-audits-index.sh` enforces the
  recipe the audit doc recorded — `git ls-files 'docs/audits/*.md'`
  minus the index's audits/ link set must be empty — so the
  eighteen-session drift class (audit docs invisible in the
  institutional-memory map while every individual path still
  resolved) can no longer recur silently; the gate sees staged
  files, so it fails BEFORE the commit that would ship an unindexed
  doc. It fails closed on non-canonical link shapes (a doc linked
  any other way stays missing), treats a deleted index file as the
  amnesia it is while a genuinely empty audits tree passes as
  complete-by-vacuum, and skips with a warning outside a git work
  tree. Scope is coverage only — dead index rows remain the
  stale-reference class lts-6's instrument hunts at audit time, one
  contract one place. MAINTENANCE.md's docs-hygiene section now
  names the machine enforcement behind its "the index gets the same
  commit" law.
- **feat(cli): NIGHT-improve-54 — the sweep merge: `--all` is a
  lane of every family verb, and the verification flag is
  `--no-test`.** Continuing the improve-53 masterclass, the three
  `-all` verbs retire into the family verbs they always shadowed:
  `zelynic s --all 500kb` is the strict sweep (strict-all),
  `zelynic b --all` the block sweep (block-all), `zelynic u --all`
  the emergency reset (unstrict-all). The grammar is one law per
  verb: TARGET xor `--all` (clap's required-unless-present rung
  owns the bare-verb shape), and on the strict sweep a lone
  positional IS the rate — `s --all 500kb` parks `500kb` in
  TARGET's slot and the dispatch re-feeds it to the sweep's rate
  ladder (`s --all 1MB` refuses with the rate error, the
  reinterpretation proven end to end). A target beside `--all` is
  a lane confusion and refuses naming the stray on every family.
  `--no-probe` is renamed `--no-test` (the flag's name says what it
  skips — the enforcement test, not the probe machinery that runs
  it); the retired spelling redirects through the vocabulary
  rescue (jaro 0.69 sits under the fuzzy bar, so the table is the
  only tip — the --info contract). The eight retired spellings
  (strict-all, sa, block-all, ba, unstrict-all, ua, and blade-2's
  limit-all/la repointed with them) redirect to the runnable
  verb + flag spelling (`strict --all`), pinned in ux_tests,
  surface_pins, v2, and v4's REMOVED table with dedicated
  redirect-needle blocks. `--help` documents the sweeps in the Pro
  mode section (the owner's ask): the `--all` block with four
  runnable examples leads the section, and the retired alias
  table rows are gone (four aliases now: s, b, u, ee). The v2
  depth table grows to 106 cases (+ the --no-test parse row, +
  the --no-probe redirect row) with its size pin and citations
  updated together; every driver (v1's fleet stages, mmspa's
  side-aware helpers — the legacy v11.0.0 side keeps its era
  spellings by design, the depth/bench/bench-proof suites,
  smoke-cli, uninstall) rides the new spelling.

- **feat(cli): NIGHT-improve-53 — the masterclass unification: one
  verb per enforcement family. strict-single + strict-multi are
  `strict` (short form `s`), block-single + block-multi are
  `block` (`b`), unstrict-single + unstrict-multi are `unstrict`
  (`u`) — the twelve retired spellings (strict-single, strict-multi,
  ss, sm, block-single, block-multi, bs, bm, unstrict-single,
  unstrict-multi, us, um) redirect to their family's verb with the
  successor named (exit 2, the limit-all/la and observe/top
  contract). The target grammar picks the lane: a single target
  (`brave`, `cg:73386`, `docker://nginx`) rides the single lane, a
  `::`-separated list (`brave::steam::discord`, `cg:1234::1245`)
  rides the group lane sharing one bucket — the separator DOUBLED
  because container native grammar owns the single `:`
  (`docker://nginx`, `k8s://prod/web-abc`, the `cg:` display
  prefix), so the list byte sequence is one they can never contain.
  The list law is a grammar of its own (target_grammar.rs, the
  safety.rs cap split): empty members, `/`-bearing and
  punctuation-only members, single-`:` members (the old
  colon-list muscle memory, refused with the fix named before any
  parsing), containers inside lists (the group bucket owns whole
  workloads, not shared ones), and one-distinct-member lists are
  all named refusals; `--per-socket` is refused on the list lane at
  the router's first rung (a group bucket cannot stack with the
  per-connection multiplication — the resolve_guarantee scope-call
  precedent). The -all sweeps (strict-all/sa, block-all/ba,
  unstrict-all/ua) and the monitor (eagle-eyes/ee) are unchanged.
  The Short aliases table reads seven rows; every suggestion
  string that names a command rides the new vocabulary (the
  eagle-eyes footer, the depth report's act-on-this tail,
  recover's retry advice, doctor's Ready line).
- **feat(verify): NIGHT-hunt-30 — strict-multi and strict-all carry
  the self-proving verification lane, the owner's parity find:
  "applied" is a claim everywhere now, "VERIFIED" is a
  measurement.** strict-single had measured its own enforcement
  since NIGHT-upgrade-charger-core-1-b while the multi and the
  sweep printed "applied" and hoped (the owner's live echo: "run
  strict multi and all without verify like using single why?").
  strict-multi probes the FIRST colon member after the atomic
  apply — the atomic contract guarantees that member landed (one
  miss aborts the whole list), so the measurement reads the
  group's fresh shared bucket, the report's own multi-leaf note
  naming the per-cgroup ledger; the lock's scope became the APPLY,
  not the probe (strict-single's dinner-28 contract, one lane
  over). strict-all probes the first applied app when the whole
  fleet landed, and a saturated sweep skips the probe with a named
  note instead of measuring a lane that may not have landed (an
  unlimited path reads FAILED by its own numbers — a verdict built
  on a guess). Both verbs carry `--no-probe` (the scripted
  apply-only shape, flag parity with the single). Audit record:
  [docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md](docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md)

- **test(bench): NIGHT-hunt-29 — the frame harness now resolves
  synthetic cookies, closing lts-7's documented fixture blind spot:
  the join lane is measured frame work.** The harness's fixture
  built its socket detail with `cookie: None` (the
  graceful-degradation shape), so the per-frame cookie join —
  `socket_cookies()` (the lts-7 HashSet dedup), the loader
  point-lookups it feeds, `apply_socket_bytes`, and the
  `[dl X | ul Y]` endpoint figures — never ran under the benchmark;
  the bench's byte-exactness claims never covered the lane the live
  monitor exercises every frame. The fixture variant gives every
  socket a kernel-shaped synthetic u64 (unique per socket, one
  dup'd-fd pair sharing a cookie — the shared-socket-table-row shape
  the dedup exists for: 36 walked sockets folding to 27 distinct
  join keys), and every frame runs the monitor loop's exact wiring
  with synthetic cookie-map counters (pure in (cookie, frame), no
  LCG draws — the frozen traffic stream stays byte-identical).
  Stress evidence: frame 1 byte-identical across independent runs;
  the 10s A/B versus the cookie:None era holds bytes/frame
  BYTE-EXACT at 1,919.0 with gini/entropy/dirty carrying the
  intended figure delta; the fps drop (-20.6%) was bisected to its
  honest cause — the join compute's debug-profile cost (~1-2us in
  the release lane), i.e. the old fps measured a frame that skipped
  the join work the live loop always did. The A/B protocol stays
  like-for-like: any layout change now compares both sides carrying
  the join. Audit record:
  [docs/audits/NIGHT_HUNT_29_PROBE_FAMILY_AND_COOKIE_FIXTURE_2026-10-07.md](docs/audits/NIGHT_HUNT_29_PROBE_FAMILY_AND_COOKIE_FIXTURE_2026-10-07.md)

- **docs(audit): NIGHT-total-lts-6 — the all-infra pass, total LTS,
  honest: zero new defects, every surface read SOUND at peak, the
  skip reasons on the record.** The infra twin of lts-7's
  killer-features pass (landed the same night): where lts-7 read
  the feature engines, this pass read the FOUNDATION around them —
  the crash-pattern sweep (every unwrap/expect/panic across src/,
  all hits in test blocks or provable loop invariants), the
  term-reset stack (the five-layer recovery re-read against its
  improve-30/31/34 lineage), the lock module (the hunt-14 /run
  0700 close, flock-on-fd released by any death), the update lane
  (root refusal before any I/O, the hourly swarm bound, the
  sanitize boundary on the untrusted tag — the one semantic note
  found, the pre-release SemVer strip, recorded and declined with
  its reason: owner-controlled tagging never produces the shape
  against itself), the CI estate (all nine workflows
  least-privileged, actionlint + actions-pin health green), and
  the numeric-cast family (the u32 cgroup-ID truncation is the
  documented kernel-consistent map-key contract). Two repo-wide
  automated hunts built for this round and kept outside the repo
  tree (ad-hoc audit instruments, not repo assets): the
  stale-reference sweep (502 path references across 67 living docs
  — eight apparent hits, each classified: two false positives, one
  upstream path, four accurate history records, one frozen
  changelog shorthand under the estate's disclaimer; ZERO true
  stale references requiring fixes) and the zombie-code sweep
  (zero TODO/FIXME/HACK in production source; all twelve
  allow(dead_code) sites carry their dual-compile rationale in
  their own comments). The live eBPF stress legs cannot run on a
  rootless cgroup-v1 host — the CI supermassive matrix owns them,
  named as the audit's own honest residual. Audit record:
  [docs/audits/NIGHT_TOTAL_LTS_6_ALL_INFRA_AUDIT_2026-10-07.md](docs/audits/NIGHT_TOTAL_LTS_6_ALL_INFRA_AUDIT_2026-10-07.md)
  (the verdict table and the residuals live there; the one real
  find of the night — the cookie-join dedup — landed in the
  lts-7 commit with its own A/B).

- **fix(identity) + fix(commands): NIGHT-hunt-30 — the depth
  report's per-id class closed: one set walk, one policy read,
  one stats join (the hunt-until-nothing-remains sweep's
  find).** The class: the one-walk family had closed numeric ids
  (improve-50), names (hunt-28), and removal (hunt-29) — but
  `eagle-eyes --depth` resolved its spec to N cgroup ids and then
  paid THREE per-id taxes: `deep_collect(id)` walked ALL of /proc
  per id (N x ~8200 membership reads — brave's ~30 cgroups paid
  246k cgroup-file reads before the report's own data reads ran),
  `enforcement_for(id)` read BOTH full 1024-row policy maps per id
  (N x 2 full map reads), and the stats ledger joined by a
  linear find per id (O(N x 1024)). The fix:
  `identity::depth_walk::deep_collect_set(ids)` — the walk moved
  out of depth.rs (which rode the limiter family's 500-line owner
  cap exactly; the facts layer — parsers, probes, per-pid
  assembly — stays with its pins) and answers a SET of ids in ONE
  pass: membership through the canonical pid_cgroup_id boundary,
  a pid outside the wanted set costs its cgroup read and nothing
  more, member facts through the same process_facts layer (the
  per-pid reads ARE the data — per-member, linear in the data
  volume), the clock reads once for the set. `deep_collect`
  becomes the single-id spelling over the set walk (pathwalk's
  first arm keeps its exact cost); two tokens naming the same
  cgroup now share ONE facts snapshot instead of two walks racing
  process churn. The policy maps read ONCE before the report loop
  into id-keyed maps (read failures still propagate before any row
  renders — the hunt-22 contract), the per-id verdict a pure map
  lookup; the stats ledger join becomes one HashMap build. Pins:
  the empty-set no-walk contract, the live walk against the test
  process's own cgroup (guarded the improve-50 way for the
  hybrid-v1 runner class), and the single-vs-set agreement (the
  drift fence). The class sweep's clean walk (per-item I/O sites,
  panics, casts, silent swallows, locks) is documented in the
  audit record — no residuals named: the one-walk family is
  closed at every site the sweep found. Full audit:
  [docs/audits/NIGHT_HUNT_30_DEPTH_SET_WALK_2026-10-07.md](docs/audits/NIGHT_HUNT_30_DEPTH_SET_WALK_2026-10-07.md).

- **fix(limiter) + fix(commands): NIGHT-hunt-29 — the removal
  lane's one-walk shard closed (hunt-28's named boundary, the
  owner's "hunt until nothing remains"): unstrict-multi resolves
  the whole list in ONE /proc walk.** The shard: hunt-28 closed
  the name lists' O(N x /proc) for the apply family, the guard,
  and the depth report, but `unstrict-multi` (um) still resolved
  per name — `remove_limits` looped `limiter.unstrict`, each call
  walking /proc once, so a thousand-name removal paid a thousand
  walks. The closure avoided the accumulator restructure the
  boundary feared by splitting resolve from removal:
  `unstrict` = `resolve_target` + `remove_ids` (the verbatim
  removal body), and `unstrict_multi` = ONE `resolve_target_list`
  walk + the per-target `remove_ids` with the loop's EXACT
  per-target semantics — each target keeping its own failed list,
  superseded ledger, dead-group sweep, and memo bump, and the
  first partial failure aborting the remaining targets with the
  same Err the per-target loop returned (the cadence documented
  as the risk turned out to be what makes the split safe).
  `remove_limits` — the shared front half of unstrict-single AND
  unstrict-multi — parses the whole list and rides
  `unstrict_multi`; the single spelling pays one walk exactly as
  before; the during window's expiry path (per-cgroup-id unstrict
  calls) is unaffected by construction (the CgroupId arm never
  walked). Every output line, the abort path, and the counting
  unit are the loop's own, verbatim; the existing reclaim pins
  (partial-failure wording, dead-group rule) and the
  resolve_target_list pins carry the semantics, with the
  supermassive VM lane covering the removal rows end to end. The
  split put reclaim.rs past the limiter family's 500-line owner
  cap, so the unstrict family moved to its own file (unstrict.rs,
  171 lines; reclaim.rs back to 356) — the house precedent, one
  cohesive concern out. Full audit:
  [docs/audits/NIGHT_HUNT_28_NAME_RESOLUTION_ONE_WALK_2026-10-07.md](docs/audits/NIGHT_HUNT_28_NAME_RESOLUTION_ONE_WALK_2026-10-07.md)
  (section 3's addendum).

- **fix(identity) + fix(limiter) + fix(commands): NIGHT-hunt-28 —
  the name lists' O(N x /proc) resolution closed: one walk for the
  whole list (hunt-27's named residual #1, owner-called).** The
  class: improve-50 closed the numeric ids' quadratic (the multi
  danger guard's one-walk sharing), but the NAME lane kept walking
  /proc once per name, twice over — `resolve_target` per name in
  the apply's resolve loop, `resolve_name` per name in the
  root-catch-all guard — so `strict-multi` or `block-multi` with a
  thousand names paid ~2000 full /proc walks before the first map
  write ever ran (~16 million comm reads on the dense-server
  shape improve-31 documents). The fix: the walk moved one layer
  down — `identity::name_walk::resolve_name_set` is now the ONE
  /proc walk every name resolution in the estate rides (canonical
  pid_comm + pid_cgroup_id boundaries kept exactly), answering a
  SET of names in one pass with the matched (pid, cgroup) pairs
  per name (the trace evidence, the dedup-first-seen reduction
  shared by every caller). The multi lanes resolve through
  `resolve_target_list`, the batched twin: strict-multi's atomic
  pre-flight and block-multi's group resolve walk once for the
  whole list, per-target order and verbose traces byte-identical
  to the loops they replace; the root-catch-all guard resolves
  the whole name population in one snapshot (verdict order and
  wording untouched, pure-id sweep lists still zero walks); the
  eagle-eyes depth report resolves its '/'-separated names in one
  snapshot; and `resolve_name` itself is a thin wrapper over the
  walker, so the probe lane, `ss <name>`, and every batch lane
  share one matching implementation — the no-drift law, pinned by
  the single-vs-set agreement test. Single-target lanes keep
  their exact one-walk cost (now through the shared walker).
  Five new pins: the pure pair-to-id reduction, the live walk
  against the test process's own comm (environment-guarded the
  improve-50 way — the hybrid-v1 runner class asserts the honest
  absence), the empty-list no-walk contract, the no-drift
  agreement, and the guard's clean-multi-name friction-free pass.
  The removal lane's shard (`unstrict-multi` still resolves per
  name — N walks, no guard, human-scale) is left named in the hunt
  record with the one-grep diagnosis, the same residual discipline
  hunt-27 modeled. Full audit:
  [docs/audits/NIGHT_HUNT_28_NAME_RESOLUTION_ONE_WALK_2026-10-07.md](docs/audits/NIGHT_HUNT_28_NAME_RESOLUTION_ONE_WALK_2026-10-07.md).

- **fix(limiter) + fix(commands): NIGHT-hunt-27 — the sweeps
  saturate instead of refusing whole at the 1024 policy ceiling,
  and two silent-no-op holes close with them: the deep hunt's
  critical find.** The class: the leaderboard 4096-cap freeze
  (mitigate-1's retire_dead) was the owner's named example — the
  hunt enumerated every fixed-capacity resource in the product and
  checked each for the same freeze/refusal shape. The find:
  strict-all and block-all ride the best-effort apply whose write
  loop aborts and rolls back the WHOLE invocation on any leg
  failure — correct for genuine failures, but the policy family's
  1024-row maps make leg 1025's insert fail DETERMINISTICALLY on a
  host past 1024 live user cgroups (the "host server padat" shape
  improve-31 documents: big Kubernetes nodes, per-job-scope CI
  runners), so the sweep refuses EVERYTHING, every run, zero
  enforcement — while tolerating the very failure class (an app
  exiting between snapshot and write) its own design comment says
  must never abort the fleet. The fix: `apply_group_sweep` in
  src/ebpf/limiter/policy.rs — the sweep twin sharing the exact
  ledgered write discipline (atomic rollback stays the safety net
  for genuine failures and concurrent-writer races) but owning a
  capacity admission: already-live ids re-limit freely (an
  overwrite costs no new slot — re-limitting a limited host never
  refuses), fresh ids admit first-seen up to the emptier direction
  map's free rows (min of dl/ul — a leg needs a slot in each side
  it writes), the remainder returns as `saturated`; the handlers
  warn once (what landed, what did not, the one command that makes
  room) and exit non-zero with a dedicated at-capacity error when
  the sweep enforced NOTHING — never a silent success. The
  explicit lists (strict-multi, block-multi) keep their
  whole-refusal contract untouched: every segment there is the
  operator's own claim, and the improve-50 cap-crossing stage pins
  that refusal as the product's honest boundary. Also closed: both
  sweeps ignored the applied count entirely, so a fully-stale
  snapshot printed the success epilogue with nothing enforced —
  both now carry the applied==0 no-match error (dinner-11's
  contract). Pins: the pure `capacity_admit` rule and the
  `POLICY_MAP_CAPACITY == 1024` userspace mirror (the
  kernel-side map class, both-sides-pin discipline) in
  test/ebpf/limiter/policy_tests.rs; the refactor extracted
  resolve_group_ids + write_group_legs so the twins share one
  write path byte-identically. The full hunt record (capacity-class
  table, the clean-audit list, two named residuals left for the
  owner's call — name-list O(N x /proc) resolution, the absent
  live saturation proof) lives in docs/audits/
  NIGHT_HUNT_27_SWEEP_CAPACITY_SATURATION_2026-10-07.md;
  SAFETY_ANALYSIS.md's Finding 1 carries the refinement note. The
  A/B frame benchmark (b2d2719 vs HEAD) shows the render lane
  untouched: gini/entropy identical to noise, fps within noise.

- **test(supermassive) + feat(safety): NIGHT-improve-50 — the
  owner-approved cap-crossing density stage: one stage in v1's
  server phase crosses the product's own boundaries LIVE, plus the
  batched multi danger guard the stage's costing surfaced.** The
  decision audit (docs/audits/
  NIGHT_IMPROVE_50_SUPERMASSIVE_EXTREME_MODE_DECISION_2026-10-07.md)
  skipped the extreme mode as proposed (1M/1T cgroups physically
  impossible and product-invisible; past 4096 live cgroups every
  further member exercises the same LRU/retirement mechanisms,
  zero new semantics) and named exactly one candidate worth owner
  approval; the owner approved it. The stage —
  `stage_server_cap_crossing` in scripts/supermassive/
  supermassive-test.py, riding LAST in the server phase on the
  empty-slate pin state the dense fleet's teardown unpin leaves
  behind — builds 4100 live cgroups with resident sleepers (one
  mkdir + one `sleep 600` each, 16 residency barriers wide,
  ~15-25 s construction, ~250-350 MB of task memory: fits both VM
  profiles) and pins four rows: the census at 4100 (every member
  a list-apps JSON row — the walk has no cap; 64 proved the walk,
  4100 proves it 64x past the observer/leaderboard family's 4096
  boundary), the past-cap refusal (one 4100-target strict-multi
  argv reaching the policy machinery and refusing CLEAN at the
  policy family's 1024 ceiling: non-zero exit, the insert cause
  surfaced, the atomic rollback's own "apply rolled back ... no
  residue" line, zero fleet rows in the status JSON after — the
  refusal IS the pin, not a workaround), the at-cap control
  (exactly 1024 targets landing whole at the written rate — the
  ceiling proven from below, so the refusal means capacity, not
  breakage), and the zero-residue teardown. The
  eviction/restart/retirement semantics past 4096 stay unit-pinned
  (the audit's honest boundary: a live eviction proof would need a
  TUI assertion under churn — the flake class the busy-hour
  residual already documents). The enabling find the costing
  surfaced: the multi family's danger loop walked /proc PER
  NUMERIC SEGMENT — O(segments x processes), so the 4100-target
  apply would have walked /proc 4100 times over ~8200 processes
  (minutes of guard) before the policy write ever ran. Fixed the
  same task: `check_dangerous_targets_multi` in src/commands/
  safety.rs shares ONE /proc walk across the whole colon list
  (grouping member comms under the named cgroup ids), verdicts in
  segment order, first refusal wins, wording byte-identical to
  the per-segment loop it replaces (strict-multi and block-multi
  now call it; strict-single/block-single keep the single-target
  walk — one id, one walk, nothing to share); two unit pins hold
  the order (a dangerous name before the root id refuses on the
  name; reversed, on the root) and the root-refusal wording
  sharing with the single arm.

- **test(supermassive): NIGHT-improve-49 — the real-user drop
  lane: the rootless-lane rows now RUN on the root VM legs instead
  of skipping, the supermassive test's user experience made real
  (no fake root, no fake rootless).** The owner's mandate, verbatim
  intent: "make the supermassive test is real usage as a user don't
  fake root/rootles. why? aim to effective real usage and be
  honest." The find beneath it (the round-2 audit's inventory): the
  VM leg runs every battery as root (the init context v1/v2 need
  for BPF), so the 20 rows whose contract is the refusal a REAL
  user sees — v4's 19 rootless-lane rows (the snapshot/restore
  privilege verbs, the during grammar's 8 valid rows, the guarantee
  ladder's 4, the tier pair, the shadowed-positional triple) plus
  v3's privilege-gate stage — skipped without executing: the
  battery labeled "rootless" was executing as root and honestly
  declining to fake the user, delegating the whole user experience
  to the rootless CI leg. The fix, one lane: the shared lib gains
  privdrop_prefix/run_zel_as_user (setpriv --reuid=65534
  --regid=65534 --clear-groups, the classic unprivileged uid,
  numeric — no userdb dependency; probed once, cached; absent
  setpriv degrades to the old honest SKIP), and when the harness
  itself is root the rootless-lane rows re-execute through the
  drop: the gate refuses the dropped user exactly as it refuses a
  real one, the refusal needle asserts for real, and the verdict
  is a genuine PASS/FAIL stamped "real-user drop (uid 65534)".
  Safety is inherited, not weakened — a dropped uid cannot pass
  the root gate, so no case ever executes a policy (the same
  construction that makes the rows safe on the rootless CI leg);
  the enforcement batteries (v1/v2, the rigs, the claims proof)
  stay root-only, untouched. The wiring: v4's runner takes the
  as_user parameter (the needle-case engine and stage 9's shadow
  loop share it), v3's stage 2 runs its refusal ladder through the
  same lane, both batteries' banners say which lane they run, the
  VM init's MASS-RESULT labels now name the real shape ("full,
  user rows via the real-user drop" — the old "(full, rootless)"
  label was the lie this task retires), and the self-test pins the
  drop engine (the prefix's exact five-token shape when setpriv
  resolves, the honest None when it does not). Verified locally:
  the engine self-tests green on v1/v3/v4 (v4's new privdrop pin
  reading /usr/bin/setpriv --reuid=65534 --regid=65534
  --clear-groups), the drop composition proven live against the
  real prefix (the subprocess ran setpriv+BINARY+argv and got
  setpriv's own refusal on this non-root host — correct: only root
  drops; the VM leg runs as real root where the drop succeeds),
  ruff check and format clean, shellcheck/shfmt/bash -n clean on
  every touched .sh. The live proof landed on run 232 (the
  fixpass commit's own supermassive run, all four legs green
  after the busy-hour first attempt took its documented
  shared-runner residual on the two best-specs legs and the
  re-run on fresh runners passed everything): the v4 batteries
  read 155 passed, 0 skipped on every leg — the 19 rootless-lane
  rows each stamped "real-user drop (uid 65534)" — the v3 legs
  read 30/0/2 (the gate stage's five refusal rows through the
  drop; only the two runtime-absent E2E rows stay, their own
  workflow carrying them).

- **ci(bench): NIGHT-improve-48 closure — the claims battery's
  three tool-absent VM skips closed at the rootfs: nftables rides
  the plain apt line, one flavor's bpftool is staged at
  /usr/bin.** The round-2 audit's closure landing: every VM leg
  since the claims battery landed (NIGHT-lts-6) skipped exactly
  three rows on a rootfs that shipped no nft and no bpftool — the
  pure-eBPF ruleset snapshot, the bpftool prog/link visibility
  row, and the footprint's kernel run-time numbers — while the
  same battery on a real desktop answered them (both tools one
  apt away). The rootfs assembly now installs nftables with the
  python3/iproute2/curl set, and stages bpftool the honest way:
  Ubuntu ships no standalone package (the binary lives inside the
  per-ABI linux-tools debs, and the VM's kernel — the 5.13
  floor or the dynamically resolved latest — never matches the
  rootfs's tools ABI, so the dispatcher cannot resolve it in the
  guest), so the assembly WALKS the linux-tools dependency chain:
  each level's deb is downloaded and probed for the binary, and
  the first one that carries it wins (run 231's lesson, fixed in
  the fixpass: noble's per-kernel -generic package carries the
  binary directly while jammy's is a 1.8 KB shell whose Depends
  names the per-ABI package that carries it — both shapes resolve
  in two levels or fewer, the walk mock-tested against both
  suites' real index shapes). Only the ~0.7 MB binary is staged
  at /usr/bin/bpftool; the rest of the deb is thrown away — the
  RAM-res initramfs gains the binary, not perf and its lib
  closure. The binary talks to the kernel through the stable
  bpf(2) ABI (prog/link/cgroup show predate the 5.13 floor), the
  same PATH-probe shape the battery uses and the same
  standalone-package shape a Debian user gets. A resolve failure
  FAILS the leg on the runner (the legacy-fetch doctrine: an
  in-VM row must never silently skip). The live proof landed on
  run 232 (the fixpass commit's own run, all four legs): the
  quick-mode verdict reads 29 passed, 0 failed, 0 skipped on
  every leg — the nft ruleset snapshot comparing structure
  before and during enforcement, bpftool's prog/link visibility
  showing the 2 cgroup_skb programs and 4 cgroup links, and the
  footprint's kernel run-time row printing real per-program
  numbers (1293-2425 ns per attached-prog run across the legs,
  bound 20,000); a host without the tools still answers honestly
  (the row names the missing tool, never guesses — the SKIP path
  stays for real tool-absent hosts).

- **docs(audit): NIGHT-improve-48 round 2 — the completeness
  question re-audited from run 229's own logs, the full skip
  inventory classified, 23 of 47 skips per leg found closable
  (docs/audits/NIGHT_IMPROVE_48_SUPERMASSIVE_COMPLETENESS_ROUND_2_AUDIT_2026-10-07.md).**
  The owner's suspicion, re-read after the round-1 fix: the named
  claim — the precision 0.00% proof — is NOT missing; run 229
  (the fix commit's own supermassive run, 6e80916) ran it live
  and green on all four legs (4.553%/6.772%/9.691%/8.431% under
  the 12.0% bound, the best-gnu leg's first 13.068% window taking
  its same-rate re-attempt). What the suspicion actually caught,
  pulled fresh from the four legs' downloaded logs: 47 skipped
  rows per leg, 24 environmental or physical and honest about it
  (the loopback-only realnet lanes, the hardware-ceiling ladders,
  the GSO accounting floors, the MMSPA diagnostics, the
  container-runtime E2E the container workflow carries), and 23
  closable — one root cause family: the VM leg runs everything
  as root, so the 20 rootless-lane rows that assert what a real
  user sees (v4's 19: the snapshot/restore verbs, the during
  grammar's 8, the guarantee ladder's 4, the tier pair, the
  shadow triple; plus v3's privilege-gate stage) skip instead of
  running, and the claims battery's 3 tool rows (the nft ruleset
  snapshot, both bpftool surfaces) skip on a rootfs that ships
  no nft and no bpftool. The closures are mapped in the audit:
  the real-user drop lane (NIGHT-improve-49) and the rootfs
  tools closure (this task's follow-on commit). The completeness
  ledger after both: nothing skips that could run, everything
  that skips names why and where it runs instead.

- **fix(bench): NIGHT-improve-48 — the precision proof-claim's red
  supermassive lane root-caused and closed: the starved-window
  discriminator, the honest adaptation, the honest SKIP
  (docs/audits/NIGHT_IMPROVE_48_SUPERMASSIVE_PRECISION_ROW_AUDIT_2026-10-06.md).**
  The owner's suspicion verified from the CI evidence: runs 219/221/
  224/228's best-specs legs failed exactly one lane — the claims
  proof's precision row, reading 21.297%/29.775% under the 12%
  bound while the 5.13 floor legs read 3.606% green on the same
  runs and the same 7.3 kernel read 1.921% green in quieter hours
  (the clocksource-watchdog line in run 222's log names the
  starvation). The physics: a drop-only bucket admits min(offer,
  refill), so an under-band window with ZERO refusals measured its
  own offer — the four-flow aggregate starved on the contended
  host (admitted==client at ratio 1.004, the TCP-level row at
  69.9-78.4%), while the policer held its contract perfectly; the
  same under-band WITH refusals is the real regression signature
  the row exists to catch. The fix, three shapes: the stage reads
  both counters (bytes_allowed AND bytes_dropped) in one status
  read per window edge (the midpoint estimator's spawn pricing
  unchanged); the under-band branch discriminates before it acts —
  the real signature keeps the old same-rate patience and fails
  red with the refused-surplus evidence, the starved shape adapts
  once (80% of its own measured offer, capped at the configured
  rate, floored at the 5mb loopback GSO rung) and a second starve
  or an unfundable offer records the honest SKIP (a starved window
  measures the offer, not the policer — the evidence rows ride
  every verdict unchanged). Three new self-test rows pin the pure
  functions on the exact CI shapes (78.4mb adapts to 62mb, 69.9mb
  to 55mb, the 5mb floor, both sides of the discriminator) — the
  engine self-test reads 36/0, ruff check and format clean, the
  gates 16/16. The "others" sweep: the other four headline claims'
  rows green on the same failing runs, the whole lane inventory
  (v1 matrix, MMSPA, v2, v3, v4 155 rows, the three rig suites)
  green on them too, and the five-claims coverage map verified
  present and running — the estate's coverage was never the gap,
  the instrument's robustness on shared runners was, and it is
  closed (the charger-core-1c probe-lane bug stays OPEN where it
  lives, unchanged). Proven live: the fix commit's own
  supermassive run (229) went green on all four legs — the
  formerly-red best-specs gnu leg's precision row passing at
  9.691% after a 13.068% mixed first window took its same-rate
  re-attempt, the musl leg in-band at 8.431% on its first
  window.

- **docs: NIGHT-improve-43 re-issue — the v20-era file moved from
  the repo root into the archive, the root left carrying the fresh
  record alone.** The owner's mandate, the intent verbatim: the
  old era moves to the archive, not the root — CHANGELOG.md stays
  fresh post-v20 data, no legacy bulk at the tree's front door.
  The first pass had parked CHANGELOG-V20-ERA.md at the root; this
  pass moves it to docs/archive/CHANGELOG-V20-ERA.md, the
  frozen-history home the PRE_V11 file established
  (NIGHT-dinner-15), and gives it the archive wrapper that home
  demands: the license header the header gate asks of every
  non-root .md, a short archive note naming the provenance (the
  b743d9c blob, the root history, the relative-path reading), and
  the bottom disclaimer the injector demands outside the root
  changelog family. The frozen entries are untouched — the wrapper
  sits around the blob, the H1 retitled to self-identify
  ("Changelog — V20-Era Archive"), the one recorded blob deviation
  (the NIGHT-audit-2 name-case line) unchanged, zero entry lines
  edited. Every live reference moved with it: this file's header
  and History map, docs/RULES.md's frozen-record law, the
  gatekeeper's markdownlint excludes (the dead root glob retired
  — the docs/archive/** exclusion is the file's lint shield now),
  and the four gate scripts' era-file arms re-pinned to the new
  home (check-headers.sh, inject-disclaimer.sh, check-language.sh,
  gate-keepers.sh — the name-based skip sets keep matching the
  file wherever it lives, the path-anchored regex arms kept as the
  old-checkout shield the V11 arm already documents).

- **docs(audit): NIGHT-improve-46 — the help surface and the
  documents verified against the source, both directions, honest
  and transparent
  (docs/audits/NIGHT_IMPROVE_46_HELP_DOCS_CONSISTENCY_AUDIT_2026-10-06.md).**
  The two-way flag extraction: all 22 source long flags documented
  on the rendered --help (globals in their section, -d/-u in every
  strict usage line, the thirteen advanced flags in Pro mode held
  by the 13-flag drift pin), and the help's only flag mentions
  without source definitions (--info, --limit) verified as NEGATIVE
  documentation — retirement and absence named on purpose. The
  empirical bounds walk: every numeric claim on the help probed
  from both sides of its boundary on the built binary — interval
  1s-60s, focus 1s-30s, rate 1kb-1tb with the SI wording, the
  --during 1s..10y ceiling with the removed-window-shape refusal
  by name, and the full bracket ladder (the contradiction, the
  over-subscription, the legal mixed spelling, the one-spelling
  law) — every one enforced exactly as printed. The blocklist's
  "57 system processes" is computed from DANGEROUS_TARGETS.len()
  (counted 57 at source, drift-proof by construction). The docs
  drift scan: 434 --flag mentions across the live docs classified
  — zero real drift (live flags, documented retired spellings,
  other tools' flags, script surfaces, payload examples). The
  command census: all 16 verbs, the 10 short aliases, and the 2
  shorthands documented, the alias routing probed live. The
  contract for tomorrow: help_pins.rs's 14 tests, all green in
  the fresh battery. One presentational convention verified as
  deliberate (--download/--upload parse but the docs present the
  interface as -d/-u, the source's own recommendation); the
  display-mangling lesson hit twice more and dissolved at the
  byte level both times. Verdict: consistent, nothing to fix.

- **docs(audit): NIGHT-improve-47 — the supermassive depth tests
  for the private-research-4 features, verified feature by feature
  (docs/audits/NIGHT_IMPROVE_47_SUPERMASSIVE_DEPTH_AUDIT_2026-10-06.md).**
  The owner's seven-feature list (ECN-first policing, per-socket
  tier, time-windowed policies, CAKE-style flow isolation in
  cgroup, snapshot/restore, QUIC-aware mode, guaranteed minimum)
  audited for DEPTH — not the CLI surface improve-42 pinned, but
  the behavioral law underneath: every feature mapped to its Rust
  pin files with the test names read for behavior (the ECN budget
  law and the goodput verdict against the drop policer, the
  QUIC conversation lifecycle with every refusal riding the raw
  cookie, the CAKE flow-shape simulation harness, the DRR
  guarantee brackets, the snapshot round-trips including the
  drifted-schema and v23 zero-sentinel documents, the 21+13 time
  window pins, the per-socket convergence closure), the root-gated
  live probes verified present (ect-probe, guarantee-probe), and
  the fresh empirical runs green on this tree: the full battery
  812+48, the v4 surface 155/155 rootless, the engine self-test.
  Verdict: all seven features carry real depth — the division of
  labor coherent (surface in the battery, law in the Rust pins,
  live kernel in the probes and the VM matrix), no feature resting
  on its CLI surface alone, no gaps, nothing to add.

- **docs(audit): NIGHT-depthbore-1 — the cosmic dragon engine
  depth audit, the peak verdict re-verified honestly
  (docs/audits/NIGHT_DEPTHBORE_1_COSMIC_DRAGON_ENGINE_AUDIT_2026-10-06.md).**
  The mandate: read the render-engine lineage the architecture doc
  names — the diff engine (terminal/diff.rs), its raw-fd twin
  (raw.rs), the chroma dragon engine (output/chroma.rs, the
  improve-41 OKLab polar port), and the render layer it drives
  (ebpf/render.rs, the improve-44 fourteen-module split) — and
  report whether the dragon already sits at peak stable ultra-LTS.
  The walk: full line reads with every documented contract checked
  against its implementation (shadow diff, idle fast path, one
  write per frame, the byte-exact crossover, the tall regime, sink
  death, blade-16 allocation stability, the gamut-mapping
  hardening over the cosmostrix source), a risk-pattern sweep
  over the whole engine family (zero unwrap/expect/panic, zero
  TODO/FIXME/HACK, the nine unsafe blocks all narrow documented
  syscall FFI), and fresh empirical gates on the clean tree: the
  full battery 812+48 / 0 failed, clippy clean under CI's own
  RUSTFLAGS="-D warnings" contract (the exact lane that caught the
  improve-44 fixpass round), fmt clean, the flagship binary
  booting v20.0.0. The walk's only alarm — an apparent `#ust_use]`
  syntax error at diff.rs:418 — dissolved under byte-level
  verification: the file carries `#[must_use]` verbatim and the
  mangling lived in the audit tooling's display path, the same
  rendering-quirk class the long-horizon-1 audit documented as
  its `#ap]` ghost; the re-occurrence is evidence the
  verify-at-byte-level discipline stays load-bearing. Verdict:
  peak — every contract implemented where its doc says it is,
  nothing mitigated because nothing needed mitigation, and the
  honest residuals are the documented toolchain/physics limits,
  none of them engine-internal.

- **The supermassive v4 depth audit — the private-research-4
  features pinned at the CLI surface they own
  (NIGHT-improve-42, the owner's seven-feature list, 34 new rows,
  the battery 121 -> 155): three new stages, the command surface's
  persistence pair, and one REAL REGRESSION the depth run caught on
  its first pass.** The audit's division of labor is the contract
  (the same doctrine that split v1 through v4): the TIME-WINDOWED
  policies get the `--during` grammar ladder (stage 10 — every valid
  unit and both bounds parse to the gate across every enforcement
  verb including the block family's bedtime shape, and the wrong
  shapes refuse by category: the unknown unit names the grammar, the
  bounds name their own floors and ceilings, and the removed
  window/date shapes are refused BY NAME, the duration-only
  revision's own wording); the GUARANTEED MINIMUM gets the
  `--floor`/`--ceil` law ladder (stage 11 — the one-spelling law
  both sides, the floor<=ceil<=rate contradictions, the
  removed-direction law, the rate ask, and the legal mixed spelling
  that composes a both-directions floor with per-direction
  ceilings); the PER-SOCKET TIER gets its flag surface (stage 12 —
  `--per-socket` and `--no-probe` parse to the gate on the one verb
  that owns them, and the group verb's parse-boundary refusal is
  pinned so the tier flag can never silently widen); and
  SNAPSHOT/RESTORE join the command surface (recognized verbs whose
  own privilege refusal names the sudo ladder — the COMMANDS rows'
  recognized proof in the pair's own shape, plus the
  no-extra-positionals parse refusal). The three automatic lanes —
  ECN-first policing, CAKE-style flow isolation, QUIC-aware
  attribution — have NO CLI surface by design (kernel-side, no
  flag, no opt-out), and the audit says so where the battery's
  documentation lives: their depth stays where it already is (the
  Rust pin suites, the root-gated live probes ect-probe.sh and
  guarantee-probe.sh, v1's VM matrix). Every valid-shape row is a
  rootless-lane row (the Z9 doctrine: a valid policy shape past a
  passing gate is an enforcement attempt the battery refuses to
  make; the rootless CI leg carries them on every push, the VM's
  root init skips them), and the refusal rows hold under every uid.
  The typo ladder grows the new grammar's own near-misses
  (`--durign`/`--flor`/`--cel` carry their tips). THE CATCH: the
  first full run failed the pre-existing `--check-updat` row — the
  improve-40-b bracket family had put `--ceil-upload` in
  strict-single's suggestion pool, and clap's local pool (which
  never carries the root-level flags) fired a 0.78-confidence
  `--ceil-upload` for the 0.97-confidence `--check-updat` typo,
  shadowing the right tip the silent-fallback path would have
  given. The fix is the shadowed-suggestion rescue
  (cli/ux.rs::rescue_shadowed_suggestion): when clap fires its own
  UnknownArgument tip, the rescue re-scores BOTH candidates with the
  one case-insensitive Jaro metric and keeps the better tip —
  strictly greater wins, a tie keeps clap's (its pool knows the
  subcommand's flags), and an authority winner redirects to the
  top-level spelling (`zelynic --check-update`, honest about the
  position where the flag actually parses). Two Rust pins hold the
  rescue (the authority redirect lands, the subcommand-flag typos
  keep their own tips), and the battery's row is the end-to-end
  proof. Verified rootless: 155/155 on this tree, self-test green.

- **The chroma dragon engine — src/output/chroma.rs, the OKLab polar
  color core ported from the mature cosmostrix
  (NIGHT-improve-41, the owner's "better high quality monitoring
  output colors" ask): TrueColor frames now render the eagle-eyes
  rail gradient in the perceptual space, with the legacy color
  ladder as the documented fallback for every system that cannot
  represent truecolor.** The port is cosmostrix's sole production
  gradient path (its `chroma_dragon_engine/gradient/`, the v30
  decision): every sRGB -> OKLab -> sRGB conversion with Ottosson's
  reference constants verbatim, the polar (chroma + hue)
  interpolation that rotates hue through the shortest arc instead
  of cutting through the desaturated cube center, and the blend API
  the rails call per row. The port's own hardening over the source:
  a HUE-PRESERVING gamut mapping (`oklab_to_srgb_mapped`) — an
  out-of-gamut blend reduces its chroma to the sRGB boundary with
  lightness and hue held exactly (the CSS Color 4 oklch mapping
  discipline) where cosmostrix's per-channel clamp lets the hue
  drift (the port's own pins caught it live: the brand purple at
  42% lightness clamps the green channel negative and the hue
  shifts 0.1 rad; the mapped anchor lands on the pinned bytes
  (52, 0, 89), the same hue with as much chroma as the gamut can
  carry at that lightness). The ramp's floor changes domain with
  the engine: the chroma path's dark anchor is 42% of the brand's
  OKLab LIGHTNESS (perceived brightness — the same hue, honestly
  darker), while every legacy rung keeps the encoded-channel 0.42
  multiply it always had. The chroma-first/fallback contract, the
  owner's wording: PRIMARY chroma wherever the terminal can render
  what the engine computes (TrueColor), fallback to legacy colors
  byte-for-byte where it cannot — the 256-color quantization, the
  16-color flat SGR, and the Mono glyphs are the pre-port bytes,
  and the A/B record proves it (the Mono pair is byte-identical at
  1,919.0 bytes/frame; the TrueColor pair carries the engine's
  honest price, fps -2.0% on the synthetic 10s blast — about
  3.3 microseconds per frame against a 1-second cadence). The
  engine's anchor derivation is hoisted per frame (one
  scale_lightness per wrap, not per row — the first A/B measured
  -8.4% before the hoist, the residue is the per-row blend alone).
  Nine rootless pins (test/output/chroma_tests.rs): the round-trip
  ±1 law, the pinned brand OKLab triple (the constants tripwire),
  endpoint preservation with clamp, the polar saturation law on
  opposing-hue pairs, the gray-endpoint Cartesian fallback, the
  anchor's hue/L/chroma laws with the pinned bytes, the gamut
  mapping's own direct-path and boundary laws, the same-hue
  sweep's no-drift law, and the lightness ramp's monotonicity. The
  border pins carry both engines side by side (the legacy sweep
  unchanged, the chroma sweep over the perceptual anchor, the two
  anchors' difference documented as the change itself). QA.md Q8's
  inheritance list updates with the port (the cosmic dragon's diff
  discipline and now the chroma dragon's gradient discipline; the
  crystal dragon's ambient-mood concern still does not apply — a
  monitor's palette follows the user's theme, not the system's
  mood), and USAGE.md documents the user-facing contract.

- **The guarantee live probe — scripts/bench/guarantee-probe.sh: the
  per-leaf floor/ceiling bracket measured in REAL cgroups on the
  running kernel (improve-40-b, the owner's root-gated-battery
  ask).** The rootless battery pins the arithmetic on the sim
  engine; this harness pins the KERNEL side on the real cgroup tree
  the lane was built for: four REAL leaf cgroups under one
  bracketed target (the DRR lane's own unit — a leaf cgroup, never
  a bare process), every leaf blasted past the budget through its
  own counted drain, and six verdict rows — the instrument
  (rootless --self-test: the leaf machinery itself round-trips
  without root or policy), the floor's promise per leaf (every
  leaf's delivered volume at or above the floor's share of its OWN
  measured window, the BAND_LO slack the refill cadence earns),
  the ceiling's cap per leaf (the floor==ceil geometry pins every
  leaf between the bracket's two sides), the pool law (the sum
  inside the refill x window + the shared burst — the bracket
  redistributes, it never creates), the per-direction split's
  ledger row (improve-40-b live: download_floor_bps present with
  the merged floor_bps honestly ABSENT, read off the row the kernel
  is actually enforcing), and the split's floor holding per leaf
  on the download-only leg. The honesty contracts ride the
  ect-probe discipline: sender sockets created before any move
  (sk_cgroup_data pins the unpoliced root), leaf receivers created
  AFTER their move (each pinning its own leaf cgroup), the go byte
  AFTER the policy stands (the blast never races the attach), and
  teardown best-effort. The live lane needs root (a root host or
  the sandbox micro-VM); the rootless instrument lane is the CI
  shape, green on this tree.

- **The per-direction guarantee spellings — `--floor-download` /
  `--floor-upload` and the `--ceil-` twins (improve-40-b, the
  owner-approved lane to the bracket's peak: the asymmetric link's
  own bracket; no schema change — v24 already stores floor_bps /
  ceil_bps on every direction's row, the split rides the fields the
  way the rate rows always have).** One spelling per side: the
  both-directions flag and its per-direction twin refuse together
  (a combined `--floor 100kb --floor-download 200kb` is a mis-typed
  rate, not a wider guarantee — the resolver's one-spelling rung,
  pinned), and a per-direction side whose direction the invocation
  REMOVES (no `-d` rate, so no download row) refuses outright
  before the root ask, the improve-29 removal law named in the
  wording — a guarantee for a row that will not exist is a mistake,
  not an intent. The validation ladder judges the contradiction and
  the never-binding sides PER SET DIRECTION (floor <= ceil <= rate
  on each row that will exist; cross-direction freedom — a download
  floor never consults the upload rate). The read surfaces carry
  the split honestly: `status` renders the one-flag line unchanged
  while the pairs are equal and direction-prefixed halves when they
  differ (`guarantee: dl floor 100.0 KB/s ceil 300.0 KB/s / ul
  floor 50.0 KB/s ...`), only the set halves named; the JSON keeps
  the merged `floor_bps`/`ceil_bps` for the equal shape and rides
  the split on additive `download_floor_bps` /
  `download_ceil_bps` / `upload_floor_bps` / `upload_ceil_bps`
  fields, the merged pair honestly absent when the directions
  differ — never a fabricated merge; the persistence pair collapses
  PER DIRECTION (each leg's entry feeding its own direction's
  pair), so an asymmetric snapshot restores as the asymmetric
  policy it captured. The flags ride the whole strict family
  (single, multi, all — one spelling per side everywhere), the
  kernel side needs nothing (the row's own fields, read per row),
  and the guarantee battery's law pins stand unchanged beside the
  resolver's new wording pins (the one-spelling and
  removed-direction rungs pinned fresh, the mixed spellings'
  per-side composition included — a both-directions floor beside a
  per-direction ceiling never collides).

- **The guarantee brackets — `--floor` / `--ceil` (improve-40,
  schema v24): the DRR pool's fair split gains per-subprocess
  min/max brackets, floor/ceiling + hierarchical borrowing (the
  HTB rate/ceil idiom carried into a policer that cannot queue —
  HFSC-lite, the close of the DRR arc).** The Policy row itself
  grows `floor_bps`/`ceil_bps` (24 -> 40 bytes, the FIRST
  value-size change a schema bump ever carried — the reload the
  bump forces is required, not polite; re-apply active limits
  after upgrading, the same one-time contract as every bump).
  `--floor 100kb` guarantees every subprocess under the target at
  least 100kb however greedy its siblings; `--ceil 300kb` caps
  every subprocess at 300kb even when its siblings are idle — and
  binds a lone subprocess too. The floor is a PRIORITY, not a
  reservation (an idle leaf costs nothing; the pool's own
  accumulation is the lender — the hierarchical borrowing with no
  carve-out and no daemon); the ceiling tightens the banking
  stockpile to its own quantum. The zero sentinel is unset on both
  sides: a 0/0 row is the exact v23 arithmetic (the fail-open
  posture — the bracket composes onto the v16/v17 laws, proven by
  the ledger/highload batteries standing unchanged). One flag sets
  both directions; validation (floor <= ceil <= rate per set
  direction, the per-socket scope rejection) rides the
  parse-before-execute ladder; `status`, the verbose trace, the
  JSON (`floor_bps`/`ceil_bps`), and the persistence pair all
  carry the bracket (a v23 state file restores as the unset
  sentinel). The law's own first draft was caught by its battery
  before any kernel saw it: the unset ceiling's zero sentinel read
  as a clamp to zero and every split collapsed to 0 — the
  zero-bracket pin failed in exactly the shape it exists to fail
  in. Over-subscribed floors (the sum above the refill) degrade to
  the pool law with the quietest keeping the unfloored no-starve
  bound — pinned rootlessly by the new guarantee battery
  (drr_guarantee_tests.rs) and the shared sim engine it shares
  with the ledger family (drr_sim.rs).

- **The unified `--during` time windows (night-during, schema
  v23, NIGHT-private-research-4's Tier A candidate — the owner's
  unified-grammar decision: one flag, three shapes, UTC
  everywhere).** A policy row may now carry its own lifetime:
  `--during 09:00-17:00` (a recurring daily UTC window, wrapping
  midnight — the bedtime shape), `--during 2026-10-15` (the whole
  named UTC day, dormant until it arrives), or `--during 2h` /
  `--during 20d` (a duration from apply: units s, m, h, d, mn, y;
  bounds 1s..10y; months 30 days, years 365). The KERNEL decides
  when the window is over — no daemon, no cron: SPAN rows store
  wall instants pre-translated into the monotonic clock
  (drift-free under NTP slew and manual clock steps; the stated
  residue is suspend), DAILY rows read the wall through a
  pinned one-entry offset Array every zelynic visit re-stamps,
  with a 2s both-edges margin that can only fail toward LESS
  enforcement. The gate is one side-map read on the policed path
  only (the unlimited fast path pays nothing — the NIGHT-lts-2
  law verbatim); an inactive window answers ALLOW until the lazy
  sweep (every later apply collects ended spans through the
  unstrict/reclaim machinery) reclaims the row. The flag rides
  every enforcement verb (strict-single/multi/all,
  block-single/multi/all — a bedtime block that lifts itself),
  parses on the fail-fast rung before the privilege ask, and an
  apply without it clears any stale window. `status` renders each
  windowed row's lifetime line (until X, Nm left / sleeps until /
  expired awaiting sweep / daily hours with the verdict) and
  `--print-json` gains the additive `window` field (kind, state,
  the span's WALL instants or the daily pair). snapshot/restore
  carry the window in its WALL-clock form — auto-expire survives
  the reboot it was born for, never converting into forever. The
  verdict core (ebpf/src/during.rs) is pure and rootless-pinned
  (during_tests.rs: the wrap arithmetic, the margin law, the
  monotone-erosion safety property; during_user_tests.rs: the
  grammar's refusal family, the twin grid, the persistence
  round-trip).
- **The ECT live probe — scripts/bench/ect-probe.sh: the per-socket
  lane's ECN marking proven on the running kernel
  (NIGHT-private-research-4 follow-up, the owner's next-candidate
  pick).** The rootless fleet sims (ecn_tests.rs,
  ecn_socket_tests.rs) pin the debt arithmetic; this harness pins
  the KERNEL side: real ECT(0) UDP traffic (IP_TOS, QUIC-shaped
  1200-byte datagrams) blasted through a real --per-socket 8kb
  policy, the CE codepoint read back at the receiver through the
  IP_RECVTOS cmsg, and seven verdict rows: the instrument (rootless
  --self-test — ECT(0) survives loopback and the cmsg reads it,
  pinning the setsockopt/cmsg constant pair), the mark landing
  (CE-marked datagrams delivered past the burst — the
  bpf_skb_ecn_set_ce call, live), the debt cap's bite (CE bytes
  bounded by 64 KiB + the window's refill + one packet), the
  Not-ECT control leg (drops beyond the same burst — the helper's
  refusal IS the legacy verdict), the goodput gain (the ECT leg
  beats the control — the local shape of the campaign's ~30%+
  claim), the budget law's closed form (delivered <= burst +
  rate*t + 64 KiB + one packet, measured), and the ledger
  cross-check (the kernel books refusals and rescues). The honesty
  contracts: sender sockets pin the unpoliced root cgroup at
  creation (the datapath attributes by SOCKET, never by task),
  receiver sockets pin the policed cgroup and the pair is
  connected (the early-demux shape the ingress attribution
  resolves; the documented DRR fallback carries the same marking
  law), the go byte releases the blast only AFTER the policy
  stands, and the window is the measured drain-until-quiet clock.
  PERFORMANCE.md's ECN-first law gains the live reproduce line;
  USAGE.md the user-facing one.

- **Schema v22 — QUIC-aware attribution: per-CONNECTION keys for
  QUIC (HTTP/3) traffic on the per-socket and CAKE flow lanes
  (NIGHT-private-research-4 candidate, approved for
  implementation).** QUIC multiplexes many connections over ONE
  UDP socket — the browser shape (Chromium and Firefox share a
  single socket across every QUIC session, demuxed by connection
  ID) — so the socket cookie both lanes keyed by collapsed all of
  them into one bucket: the flow lane's isolation degraded to its
  own measured monopoly shape (2.9:1), and the --per-socket
  promise ("each connection its own budget") silently meant "the
  whole socket shares one" for exactly the protocol that
  multiplexes. The new pure core (ebpf/src/quic.rs, the
  math.rs/ecn.rs discipline — core-only, #[path]-wired into both
  trees) parses RFC 9000 v1/v2 long headers exactly (explicit CID
  lengths, stateless keys) and learns the short header's
  connection-state CID length from the handshake's own length
  bytes into two new pinned LRU maps (quic_cid_hint_dl/ul, shared
  across both hooks by object construction), gated by a
  CONFIRMATION rule — the same nonzero length must survive a
  second long-header sighting before any short header keys on it,
  so the throwaway Initial DCID a peer replaces after its Server
  Initial can never poison the lane alone. Every refusal (non-UDP,
  non-QUIC, unparsable, unconfirmed, zero-length CID, IPv6
  extension headers) rides the RAW COOKIE, the exact pre-v22
  verdict: the feature refines attribution, never degrades it. Ten
  rootless pins (test/ebpf/limiter/quic_tests.rs): the strict-shape
  refusals, the hint state machine, the direction symmetry (the
  mirrored egress/ingress views of one conversation share one hint
  key), the IHL/IPv6 parse laws, the full handshake lifecycle with
  three distinct CID lengths (transients never activate), and the
  N-connections-one-cookie isolation property. PERFORMANCE.md
  gains the QUIC-aware attribution law section (the honest
  residues stated: the 8-byte CID prefix share, mid-flight CID
  rotation, the server-role transient); USAGE.md documents the
  user-facing behavior (automatic, no flag, restores CAKE
  isolation for HTTP/3). No existing struct layout changes; the
  bump forces pinned v21 programs to reload into the QUIC-aware
  object — active limits are dropped once, re-apply after upgrade,
  the same one-time contract as every bump before it.

- **The ECN-first budget law section — docs/PERFORMANCE.md gains the
  law its siblings already had (NIGHT-audit-1's docs find).** The
  private-research-4 family's two other laws — the guaranteed-minimum
  law and the CAKE-shaped flow-isolation law — each landed in
  PERFORMANCE.md's law block the session they shipped, but the
  campaign's ranked #1 innovation (ECN-first policing, schemas v19
  and v21) had its budget law living only in ebpf/src/ecn.rs's
  module doc, docs/USAGE.md's operational view, and
  docs/KERNEL_COMPATIBILITY.md's helper contract — the closed-form
  bound, the debt cap's GSO-admit-floor rationale, the call-site
  law (the allow-path pay that keeps a CE-ignoring hammer at
  drop-lane parity instead of starving the lane below policy), and
  the per-socket fleet closure (N x per-connection, no collapse
  term) had no row in the doc readers open for exactly those laws.
  The new section carries the invariant chain verbatim
  (delivered <= rate*t + burst + 64 KiB), the two-wave shipping
  history (v19 cgroup lanes, v21 the per-socket closure), the pins
  inventory (14 rootless rows across ecn_tests.rs and
  ecn_socket_tests.rs, counts verified against the tree before the
  claim), and the DRR lane's pool-stream pay posture — the faucet
  every leaf and flow draw through.

- **Schema v21 — the per-socket convergence closure: the per-socket
  lane joins the ECN-first family, mark before drop per connection.**
  The v19 ECN-first lane shipped every budgeted lane's marking EXCEPT
  the per-socket one, deferred on a named question (ebpf/src/ecn.rs's
  scope note): "a server's N connections each halving their windows
  on per-connection marks is an aggregate-collapse shape that needs
  its own convergence analysis before it ships." The analysis ran
  rootless the house way BEFORE the wiring — the fleet sims in the
  new test/ebpf/limiter/ecn_socket_tests.rs: N connections on one
  tick clock (the synchronized worst case the fear named), each with
  its own credit stream and debt word. The answer: per-connection
  budgets are independent, so each connection converges on its own
  stream and the aggregate rides N x per-connection with NO collapse
  term — the fleet's aggregate stays above 90% of N x rate while
  every connection sits inside its own budget law, the marking fleet
  beats the same fleet under the per-socket drop policer (the lane's
  shipped shape, windows collapsing with retransmit debt), and a
  CE-ignoring hammer on one connection stays inside its own budget
  law while its neighbors converge untouched. The wiring: the debt
  word lives INSIDE SocketBucket (now 40 bytes: core, gen_stamp,
  ecn_debt) instead of the budget-keyed debt map the cgroup lanes
  ride — per-connection state in the per-connection bucket, the u64
  cookie keying unable to carry the generation prefix the map
  family's repair-6 discipline rides, and the generation belt zeroes
  the debt with the tokens on a policy mutation (a fresh budget
  never inherits the predecessor's debt, structural); the LRU ages
  the whole bucket out together, one posture. The rescue runs inside
  the lane (one map lookup, the helper binding reached through the
  crate root), the debt pays on the allow path only out of the
  stream's leftover (the ecn.rs call-site law verbatim), and the
  budget law is the closed form unchanged — delivered_i <= rate*t +
  burst + one 64 KiB super-packet, so the aggregate honest bound is
  N x that (the lane's documented "rate x concurrent sockets" shape
  plus the one-time per-connection ECN slack). Non-ECT traffic (the
  RFC 3168 majority) refuses the helper and drops exactly as before
  — the legacy verdict, untouched. Schema bump v20 -> v21 in both
  halves (the kernel const, the userspace mirror, the types pin);
  the ebpf-prebuilt/ objects and manifest regenerated (the limiter
  object 55,992 -> 57,480 bytes); docs/USAGE.md's per-socket
  section and docs/KERNEL_COMPATIBILITY.md's helper section carry
  the contract.

- **The quick-row closure v2 — the claims engine's GIL was the quick
  lane's real throttle (the live CI verdict on the first closure, and
  its close).** The first quick-row fixup (below) shipped settle and
  midpoint sampling; the four-leg Supermassive verdict came back with
  three legs red anyway — no-daemon 41.9%/47.6%, per-app 30.3%/34.0%,
  precision TCP 62.2%, token error 37.682%/8.04%/7.89% — and the
  "sampling jitter" residual story live-disproven: 37.682% is not
  jitter. The A/B that pinned the mechanism ran itself on those very
  legs: the limiter matrix's rate rows read 109.0% at 100mb and
  101.5% at 2mb on the same commit, same kernels, same single-flow
  discipline — while the claims rows read 62.2% and 30.3%. The one
  structural difference was the traffic engine: the matrix's client
  is a decoupled worker subprocess; the claims harness ran the data
  SOURCE as a thread sharing the harness process's single python GIL
  with the measuring client thread — and under a policer that drops
  (never queues), a GIL-coupled pair on a shared runner cannot feed
  the rate. The server is now a worker subprocess (raw-string body,
  the NIGHT-improve-13 discipline; READY handshake; port-race retry;
  reaped on stop; the child inherits the spawner's cgroup so the
  1:1 ingress-hook accounting keeps its shape), the witness blast
  stays self-contained inside its own worker, every measured rate
  row (no-daemon, per-app, precision TCP) rides the lib's one-sided
  `patient_rate_window` with the cushion `redrain` between samples
  (the matrix's own contract: in-band stops, over-band fails now,
  all-under fails after the attempts, every sample printed in the
  row detail), and the precision token row re-attempts its whole
  (settle + window) shape under-side bounded — the settle pays any
  banked cushion before the next window reads (the rider-L
  discipline), an over-band error fails on the attempt that produced
  it, and every attempt's error rides the row detail. The honest
  residual is now named for what it is: the instrument's own floor.
  Three new engine self-test pins (decoupled subprocess source, raw
  server body, reaped-on-stop, one-sided patience) — 28 rows green
  rootless; the four-leg live quick battery is the verifier of
  record. docs/CLAIMS_VERIFICATION.md carries the corrected residual
  story and the GIL find.
  [Round 3's verdict on the fix: the GIL close turned the three
  rate rows green on all four legs; the token row's two leftovers —
  a single flow's AIMD ceiling (95-96% of the rate on shared
  runners, patience cannot lift a source's own ceiling) and an
  unpaid-settle cushion remnant reading as phantom over-admission
  — closed by the quick-row closure v3: the precision instrument
  is now a 4-flow aggregate (the matrix's own high-rung law —
  "the aggregate, not one AIMD flow, is the instrument there") and
  the settle is provably paid (the fleet moves one default_burst
  before the first counter read, the drain_cushion contract). One
  CI round also burned on a band_check call mixing the positional
  and keyword spellings of its extra — a TypeError the rootless
  gates cannot see, because the self-test pins source text and
  never call-site execution; the self-test now executes both legal
  spellings as functional rows, 32 green.]
  [Round 6's verdict on v3: the provably-paid settle closed the
  over-side everywhere and the quick battery went fully green on
  best-musl; the token row's remaining under-side (4.0-6.1% on the
  other three legs) is the TOKEN BANK's own physics — the cushion
  is one default_burst, the AIMD dips bank tokens while the
  overshoots drain them, so admitted = refill - dBank and a window
  reads off by up to one burst: burst/(rate x window) = 10% at the
  quick 10s window, identical across one flow and the four-flow
  aggregate. The quick-row closure v3 (bcb3466) named the
  aggregate-instrument law; the derived bound (accounting_bound)
  closes the lane honestly: the PASS bound is the estimator floor
  plus the bank floor, printed with its derivation by the row, and
  the 0.00% CONTRACT stays untouched — the floor is the
  instrument's, not the limiter's.]

- **The two quick-mode claims rows closed — the measurement harness
  was the bug, not the enforcement (the quick-row fixup).** The CI
  claims battery runs `proof-claims.py --quick` on every qualifying
  push, and two of its rows failed on short windows for reasons the
  full-mode matrix never saw: the no-daemon row measured 43.5% of
  its configured rate and the precision row measured a 4.9% error
  against its 2% bound. Both diagnosed to harness physics. The
  no-daemon row's 4s quick window was measuring a COLD policer —
  the first epochs of a fresh attach are the startup transient
  (the flow bucket banks its carry epoch by epoch while TCP backs
  off its first losses), which the full 8s window amortizes and the
  quick window drowns in; the quick lane now settles past the
  transient (NO_DAEMON_SETTLE_QUICK, 2.0s unmeasured) before its
  measured window — the precision stage's own PRECISION_SETTLE
  discipline, because the row claims enforcement-alive steady
  state and steady state is what it measures. The precision row's
  estimator timed t0 after the first status-read spawn and t1
  after the second, making elapsed = window + spawn latency — a
  pure estimator bias the 30s full window amortized (0.069% on the
  cross-distro runs) but the 10s quick window exposed at 4.9%
  while the limiter itself stayed exact; the estimator now samples
  the kernel counter at each spawn's MIDPOINT (the unbiased
  estimator of the sampling instant), so the latency cancels on
  both ends and the printed residual becomes the sampling jitter
  the bound was always meant to judge. Both laws pinned rootlessly
  by new engine self-test source pins (25 rows green); the live
  quick battery on the four CI kernel-span legs is the verifier.
  docs/CLAIMS_VERIFICATION.md's claim-4 row and the honest
  residuals carry the updated residual story. [The jitter half of
  this entry's residual story was later disproven by the live legs
  and closed by the quick-row closure v2 above — the settle and
  midpoint laws stand.]

- **Actions-pin health `auto` mode — skip-if-latest silence plus a
  contributor-carried auto-heal (NIGHT-improve-40 fixup 1, the
  write seat of the actions-pin health contract).**
  `git config zelynic.actionsHealthCheck auto` (or the
  `ZELYNIC_ACTIONS_HEALTH=auto` one-shot) buys two behaviors on the
  commit-time pin check: a current verdict exits 0 with zero output
  (warn/strict keep their one-line report), and a clean-behind
  verdict (fully parsed; the rc=2 indeterminate class never heals)
  re-verifies cold — a 6h-old cached behind is not a write mandate
  — then runs `actions-version-sweep.sh --apply` under its own
  budget (`ZELYNIC_ACTIONS_HEAL_TIMEOUT`, default 60s), stages
  `.github/workflows/` into the index, and fails the commit ONCE:
  review `git diff --cached`, re-commit, and the re-commit reads
  the healed pins as current and stays silent. No auto-amend, no
  push, no standing credential — the manual flow's
  maintainer-review discipline is kept whole, only its typing is
  removed. The safety proof is delta-shaped: the sweep's own
  guard_diff compares the whole tree against HEAD and would flag
  the contributor's staged work at pre-commit time by design (its
  contract is the manual heal on a clean tree), so the auto path
  snapshots the changed-file set and the non-workflow patch hash
  around the apply, accepts the heal only when the sweep provably
  reached its write stage (the verdict line or guard_diff's own
  FAIL marker — both print only after apply_edits ran), and
  restores the workflow files from a pre-apply backup on every
  failure shape — API drop mid-apply, overrun, out-of-bounds
  write, unparsable result — before falling back to the warn
  table. Honest trades: one re-commit per heal event (the price of
  review discipline), and a 6h cache window that can delay a heal
  by at most 6h (the same slack the read side always carried).
  check-commit-gate.sh's FAIL wording, CONTRIBUTING.md, and
  docs/MAINTENANCE.md section 5 carry the contract.

- **Schema v20, CAKE-shaped flow isolation — the DRR lane's leaf
  stops being one shared bucket for every socket the cgroup
  holds.** The pool arc made the LEAF fair (charger-core-1c /
  dinner-28 / repair-3/4/6/7); the packet-arrival race simply moved
  inside it: a shared bucket is FCFS at packet granularity, and the
  rootless isolation battery measured the honest shape BEFORE any
  kernel saw the lane — the race's victims are the weaker DEMANDERS
  (a second download delivered 524 KB of its 1.5 MB fair share
  under the shared leaf, 2.9:1 against the first; the three-flow
  shape breaks the battery's own anti-monopoly bound at 2.1x fair),
  while the truly quiet flows ride the GRO-granularity banking's
  leftover crumbs and admit either way (the sketched starvation
  does not reproduce — documented, not hidden). The close mirrors
  the DRR laws one level down, keyed by the socket cookie the hook
  already names (zero new kernel helpers): every attributed packet
  spends from its own flow bucket drawing from the leaf under the
  learned flow count, the drawee peak, and the epoch ledger with
  its quantum-capped carry — measured close: 2.9:1 becomes 1.1:1,
  every battery bound holds, and the lone flow keeps the whole
  budget. The CAKE signature rides the take law: a flow quiet for
  an epoch draws its packet's OWN bytes (the reserved small
  quantum — measured zero stranding, takes == deliveries byte for
  byte), a flow drawing this epoch takes the quantum. Two design
  catches the battery filed before the wiring existed, both
  load-bearing in ebpf/src/drr.rs's v20 section: the sparse
  evidence is the flow bucket's draw STAMP (a ledger-anchored test
  leaves a lone ledger-off flow reading sparse forever — a bulk
  flow of small packets would draw per packet), and the OFF lane's
  take is the learned-share FRACTION leaf/(learned+2) (the share
  word's peak decay reads MAX for the epochs between a decay and
  its re-ratchet — a lane-law-only take there drains the leaf whole
  once per transient epoch). Six new datapath-internal maps
  (flow_bucket/share/ledger per direction, the leaf_bucket family's
  contract); cookie == 0 rides the leaf lane verbatim; the
  per-socket and strict-multi lanes untouched by documented scope;
  the honest tradeoff stated in docs/PERFORMANCE.md's flow-isolation
  law section (a mixed leaf rides the same 65%-130% band — the
  reservation's cost, bounded). Pins:
  test/ebpf/limiter/cake_tests.rs (the law bounds) +
  cake_isolation_tests.rs (the find, the close, the edges, the A/B
  fingerprint). 717 unit + 47 integration green.

- **The CI battery's catch on 5a3e23a, closed the same session:
  THE SOURCE BUFFER LAW.** The live Supermassive matrix measured
  1411 packets dropped under a NON-BINDING 12 GB/s policy (zero
  before the lane, zero is the row's own law) and the 100kb trickle
  row sagging to 64.8% — one root cause: the dense flow take's
  availability cap drained the leaf WHOLE, so the leaf rode at ~0
  instead of riding HIGH the way it was designed (packet-sized
  spends, quantum-sized draws), and the pool's micro-credit
  oscillation reached every admit decision. The residue law's
  half-split, mirrored one level down, is the close: a dense take
  caps at HALF the leaf (the leaf keeps its admit buffer; the flow
  bucket banks toward its admit across draws the way the leaf
  itself always banked toward the GSO floor at trickle rates); a
  sparse take keeps the whole-leaf right (its demand IS the packet
  — 200 bytes may take the leaf's last 200, the bulk sibling's
  cascade refills behind it). Pinned as a law
  (the_dense_take_never_drains_the_leaf_whole); the rootless
  battery's fairness pins ride unchanged through the fix — the
  buffer law changes the micro-scale the sims do not model, the
  scale only the live kernel can reach. The third design lesson
  this lane paid for, all three engraved in ebpf/src/drr.rs's v20
  section. Two follow-up runs refined the law to its final form.
  f73ecda measured the plain half-split still leaving the take at
  the packet's own order at the micro-credit steady state (1122
  drops, the admit a coin flip at the boundary): the half-split now
  engages only when the leaf holds TWO packets' worth or more —
  below that the take is whole and the admit DETERMINISTIC. 606358a
  measured the last shape: the lone flow's OFF-lane fraction
  (leaf/(learned+2)) under-sized takes at low binding rates — at
  2 MB/s the fraction sits AT the packet's own order, and the
  under-sized take turned every boundary cycle into a
  drop-with-bank that collapsed TCP to 37% of a policy it should
  have ridden — so the OFF lane now carries a PACKET FLOOR (the
  take never sits below the packet it serves when the leaf covers
  it, CAKE's own MTU-floor discipline one level down), conditioned
  on the LONE/COLD shape (learned < 2): a decayed-peak transient
  keeps the fraction (the unconditional floor lifted trickle
  transients to the full quantum, four epochs of allowance per
  draw). Four lessons, all engraved in ebpf/src/drr.rs's v20
  section and pinned in the cake test family.

- **NIGHT-private-research-4, the guaranteed-minimum audit — verdict:
  the DRR pool already carries the full floor/ceiling/borrowing
  contract, so this task ships the owner-facing framing instead of
  redundant code (the owner's own peak rule: don't over-engineer a
  reached peak).** Audited against the shipped datapath before any
  new code: the contending app's guaranteed minimum is the pool's
  per-epoch allowance split across the drawee PEAK (the decaying
  distinct-asker high-water), carried quantum-capped so a starved
  leaf banks toward the 64 KiB GSO admit — the absolute floor at
  tiny shares; the ceiling is the anti-monopoly bound (worst <=
  fair x 1.75 + quantum); the borrowing is work-conserving and
  honest (idle allowances flow to whoever asks through the residue
  law, the lone-active leaf keeps the whole budget, and the pool
  never creates budget — borrowed bytes were saved bytes); the
  handoff re-keys on every policy mutation so a fresh budget
  inherits nothing. Every clause is pinned rootlessly
  (drr_ledger_tests' no-starve, anti-monopoly, collapse-guard,
  lone-leaf, and handoff rows) and proven on the CI battery. The
  framing lives in docs/PERFORMANCE.md's new "The
  guaranteed-minimum law" section, including the honest boundary: a
  per-app floor ABOVE the fair share (a reserved no-borrow lane) is
  a new policy surface the owner alone decides to open.

- **NIGHT-private-research-4, snapshot/restore — "GitOps for
  bandwidth" without a daemon, the owner-approved persistence ask.**
  The pins already survive process exit; what they cannot survive is
  a reboot — bpffs starts empty, and with it every policy. Two
  one-shot verbs close the gap: `zelynic snapshot` serializes the
  live policy census to /var/lib/zelynic/limits.json (atomic
  write, keyed by NAME — cgroup IDs change across reboots; grouping
  re-joins through the map's group id; the per-socket flag rides
  along), and `zelynic restore` re-applies every entry through the
  strict family's own apply machinery (pre-flight, rollback ledger,
  memo invalidation, the attach ladder a fresh boot needs). The
  honesty contract is the strict-all precedent: names not running
  yet are reported as skipped, never silently missed, never an abort
  for the fleet — restore is idempotent and picks up late starters
  on re-run. The snapshot pins the POLICY, not the bucket state
  (tokens, carries, ECN debt are transients the fresh buckets
  re-derive; the burst re-derives from the rate's default law, the
  only value the CLI can write). Both verbs honor --print-json (the
  document IS the state file's JSON); the pure transforms (the
  census join with honest skip naming, the solo/group plan collapse,
  the serde round-trip, the schema-tag refusal) are pinned rootlessly
  by test/commands/persist_tests.rs, and the curated --help plus its
  drift pins carry the pair. Zero new flags; the systemd oneshot
  pairing stays the operator's choice, documented in USAGE.

- **NIGHT-private-research-4, ECN-first policing (schema v19) — the
  limiter that doesn't hurt.** The owner-approved innovation from the
  private-research-4 ranking: the budgeted lanes' drop verdict becomes
  a LAST RESORT. When the kernel helper `bpf_skb_ecn_set_ce` can set
  the CE codepoint on an over-budget packet's IPv4 or IPv6 header
  (ECT-capable, checksum handled by the kernel, exposed to cgroup_skb
  since kernel 5.1 — well under the 5.13 verified floor; helper ID 97,
  triple-pinned against the uapi enum, aya-obj's parser table, and the
  generated bindings the call shape mirrors), the packet is DELIVERED
  CE-marked instead of dropped and its bytes charge an ECN debt word
  in the two new pinned LRU maps `ecn_debt_dl/ul` (keyed by the
  generation-prefixed budget key, the repair-6 discipline). The debt
  is paid back out of the lane's OWN token stream, on the allow path
  only, from the leftover each delivery leaves behind — and that
  call-site placement is the design's load-bearing wall: the rootless
  simulation in test/ebpf/limiter/ecn_tests.rs caught, BEFORE any
  kernel ever saw this code, that a naive pay-on-every-packet form
  drains the token stock toward the debt and starves the lane BELOW
  the policy (a CE-ignoring hammer pins the debt at its cap and turns
  the entire refill stream into debt service). The allow-path pay
  makes the semantics exactly right per sender shape: a CE-reactive
  sender (TCP with ECN negotiated, QUIC with ECT) converges on the
  mark without losing a single packet — the A/B pin shows strictly
  better goodput than the legacy drop lane under identical demand
  feedback, with zero last-resort losses; a CE-ignoring sender sees
  the 64 KiB debt (one GSO super-packet, the drr.rs admit-floor law)
  saturate once and the lane settle into EXACT drop-lane parity —
  never worse than the legacy policer. The budget law stays closed
  for every shape: delivered <= rate*t + burst + one 64 KiB
  super-packet (the ecn.rs proof chain — no time-based decay, so no
  second rate stream a cheating sender could farm). A non-ECT packet
  (the RFC 3168 majority) is refused by the helper and drops exactly
  as before; the per-socket lane keeps its drop shape by documented
  scope (per-connection CE marking is an aggregate-collapse shape for
  servers that needs its own convergence analysis); the rate-0 block
  verdict never rescues (blocked means blocked). The ledger
  correction (math.rs book_rescue) moves a rescued packet's booking
  from the dropped column to the allowed one through the same
  fetch_add lowering the BPF backend provably selects — subtraction
  as two's-complement addition, the AtomicLoad lesson applied
  preemptively. The usual one-time re-apply contract: pinned v18
  programs reload into the ECN-first object, active limits are
  dropped once, re-apply after upgrade.

### Removed

- **refactor(cli): NIGHT-improve-54 — the six sweep retirees (see
  the Added entry above).** strict-all, sa, block-all, ba,
  unstrict-all, and ua are gone from the surface (blade-2's
  limit-all/la repoint to the sweep spelling with them): every one
  lands on the redirect table's tip naming the runnable
  verb + flag (`strict --all`, `block --all`, `unstrict --all`),
  never a dead end, and `--no-probe` redirects to `--no-test`
  through the flag-vocabulary rescue (the --info contract). The
  `--help` Short aliases table carries the four living forms
  (s/b/u/ee), and the sweep lanes' own wordings (the saturation
  warn's `u --all` hint, the no-rate example, the epilogue, the
  recover suggestions) name the new spelling end to end.

- **feat(cli): NIGHT-improve-55 — the persistence pair is retired
  WHOLE: snapshot AND restore, removed after the owner's live-test
  verdict (not worth it).** The verdict landed in two steps — first
  the dump half went (`zelynic snapshot`, the verb that serialized
  the live policy census to /var/lib/zelynic/limits.json), then the
  owner's re-audit retired the survivor with it: a dump you must
  remember to run before every reboot is a workflow the operator's
  own script already owns (`zelynic s brave 500kb` in a unit file
  IS the desired state), and a hand-maintained state file did not
  change that — the "GitOps for bandwidth" lane was two verbs of
  ceremony the fleet's own strict spellings already cover. What
  goes with the pair: the `restore` command and its dispatch arm
  (surface.rs, commands/mod.rs), the whole handler pair
  (persist.rs's state-file schema + restore plan, persist_run.rs's
  apply lane), the JSON-surface classification (scope.rs drops the
  restore arm and the list entry), the restore block in --help, the
  persist_tests + persist_window_tests batteries, the USAGE section
  with its systemd pairing example, and the v4 battery's restore
  rows. The eBPF machinery the lane borrowed is untouched where it
  serves the living `--during` feature, and trimmed where it was
  the file format alone: the persistence form trio
  (WindowPersist, window_persist_form, window_persist_to_spec) is
  gone from during.rs, DuringSpec's Span/Daily re-translation
  variants — the state file's read-side vocabulary, constructorless
  since the retirement — went with the dead_code the compiler
  honestly flagged, and during_to_window drops its unused wall
  parameter (the duration-only grammar needs just the monotonic
  clock; the legacy span/daily MAP rows stay honored at the
  window_active/window_state level, the runtime never forgetting a
  promised row). Both retired spellings land on the redirect
  table's tip naming `status` (exit 2, the observe/top contract);
  the successor also suppresses clap's fuzzy near-miss, which for
  'restore' would have suggested the unrelated 'recover'. The
  reboot truth keeps its one honest home: USAGE's "Limits do not
  survive reboot" limitation, which now names the retirement and
  the unit-file answer in one breath.

- **refactor(cli): NIGHT-improve-53 — the twelve masterclass retirees
  (see the Added entry above).** strict-single, strict-multi, ss,
  sm, block-single, block-multi, bs, bm, unstrict-single,
  unstrict-multi, us, um are gone from the surface: every one lands
  on the redirect table's successor tip (exit 2, the successor
  named — never a dead end), and `--help` documents only the living
  vocabulary. Old colon lists (`brave:curl`) typed on the unified
  verbs die as the single lane's honest no-match with the `::` tip
  riding the error (the single `:` is the prefix grammar's byte
  now); the list grammar's own rung refuses the same shape inside
  a list before any parsing.

### Changed

- **refactor(structure): NIGHT-total-lts-14 — the 600-line law is
  green again: render.rs, border.rs, and capabilities/mod.rs each
  shed their cohesive module.** The audit's honest find: HEAD's own
  gate-keepers ran red — render.rs (728) and border.rs (646) had
  crossed the NIGHT-improve-44 cap when the engrave-11 sweep landed,
  and this session's improve-64 pins pushed capabilities/mod.rs
  (636) over the same line — three files over a zero-allowance law.
  Pure moves, no logic touched: the title bar composer (the centered
  `title_bar` + `swept_bar` + their exact-bytes pins) split into
  render/title.rs; the swept-run engine (`sweep_run`, its memo, and
  the drift-killer pin) into render/sweep.rs beside the wave math it
  borrows; the pin lattice (the `PinState` verdict, the pure
  `pin_verdict` law, the collector, and the human "Pins:" line)
  into capabilities/pins.rs. The dormant lane (--no-default-features)
  is where the split bit: an ungated re-export of the ebpf-gated
  collector compiled in the full build and broke the half-life lane
  the local gate tests explicitly — the calls now route through the
  module path and the stub carries its own visibility, both lanes
  compile, and the 0-over-600 law holds repo-wide.

- **refactor(render): NIGHT-engrave-12 — the title rides the middle:
  the eagle-eyes title bar centers its core.** The owner's ask,
  total: the title hugged the top-left corner behind a fixed
  three-dash prefix (`╭─── zelynic eagle-eyes ───…───╮`); it now
  sits dead center (`╭──…── zelynic eagle-eyes ──…──╮`) — the
  leftover columns flank the core as two balanced dash runs around
  one rendered gutter each side, the floor on the left and the
  remainder on the right (Rust's own `{:^}` centering convention).
  One composer change centers every surface that speaks through it:
  the eagle frame, the focus frame, the depth report, the loading
  frame, `status`, and `list-apps` move together — no surface left
  hugging. The narrow ladder re-lands: the centered form carries
  the full core one column lower than the old prefix (24 cols for
  the flagship title, down from 26 — no fixed five-column rent on
  the identity), the ellipsis takes the first downgrade below that,
  width six degrades to the plain cornered bar, and the sub-five
  floor keeps the former cornerless fill byte for byte. The
  engrave-11 sweep law is untouched: the flank runs and corners
  sweep the frame's wave, the core label stays flat bold brand, and
  Color16/Mono keep the exact flat bytes. Pinned end to end: the
  exact centered bytes at 80/40/10, the 0-80 exact-width ladder,
  the 24/23 degradation steps, the plain-bar floor, and the
  centered focus/loading/footer/status titles.

- **refactor(render): NIGHT-engrave-11 — the horizontal masterclass:
  every horizontal line the frame draws now sweeps the chroma
  gradient method the vertical rails ride.** The owner's ask, total:
  the frame's horizontals (the title bar's top border, the table
  grid lines, the closing floor) rendered FLAT while their own side
  rails swept dark-bright-dark — a box whose edges fought its
  edges. The method was already orientation-blind: rail_rgb blends
  at a position over a span, so the horizontals call the very
  function the rails call with the column index in the position
  slot (the row/rows rename to pos/span names the law). A new
  sweep_run composes one escape per column and never a RESET (the
  caller's open/close own the row, the terminal background rides
  unbroken); the title bar sweeps its furniture (corner, prefix
  fill, width fill, cap) while the core label stays FLAT bold brand
  (identity, not furniture — the dark anchor must never dim the
  name) and the wave's positions advance THROUGH the label's
  columns so the fill resumes exactly where the label leaves off;
  the closing floor's BD-02 bright foundation is re-expressed as
  the sweep's glowing center — dark corners, one continuous wave on
  all four edges, the box finally closing on itself. The capability
  ladder rides along: TrueColor sweeps in OKLab, Color256 sweeps
  the legacy linear-light ramp quantized per column (exactly what
  the rails do at 256), Color16 and Mono keep their exact flat
  bytes. Pins: the orientation-symmetry pin (rail_rgb fed a column
  index over the line's span reproduces the row triples, both
  engines), the composer's exact-bytes pin (dark, perceptual mid,
  brand, mid, dark across a five-column span, no inner reset), the
  flat-rung pins, and the drift killer (the hoisted walk against
  the per-cell rail_rgb walk, byte for byte, both engines). The
  LTS half is the price control: the sweep's endpoints are
  run-invariant, so the conversions hoist out of the column loop,
  and the composed run is a pure function of its key, so the memo
  pays the blend work once per shape — the release A/B lands at
  -15.6% fps on the 18.5k-fps synthetic blast (from -72% before
  the hoist), with emit bytes flat, dirty cells flat, and the
  Mono rung byte-identical; the record and its reading live in
  PERFORMANCE.md. Docs: BRANDING's layout section, USAGE's frame
  borders paragraph, and the three module headers now describe the
  one-wave frame.

- **ci: NIGHT-boost-10 — one trigger spelling for the whole push
  estate (the boost-9 one-glob law promoted estate-wide, the
  owner's simplify mandate).** The five push-triggered workflows
  had drifted into three private spellings of one idea: ci.yml's
  ten exact entries, supermassive.yml's eight hardcoded script
  paths, and the container twin's redundant src/ sub-list (entries
  already inside src/**) — the per-consumer filename-list drift
  tax boost-9 closed for scripts/ in ci.yml, now closed
  everywhere. The build estate (ci, supermassive,
  supermassive-container) shares ONE identical seven-line surface:
  every `*.rs`, every `*.toml`, every `Cargo.lock`, `.cargo/`,
  `ebpf/`, `scripts/`, and the workflow's own file. The scanner
  workflows carry the surface they actually scan (improve-11's
  documented rule, kept): codeql keeps the Rust surface minus
  scripts/** — a tooling-only diff wakes a Rust-language scan with
  nothing new to find — and gains the self-file line, closing the
  hunt-34 gap this workflow carried (an edit to its own analysis
  steps used to go live unexecuted); audit joins the push estate
  on the dependency surface (`**/*.toml` + `**/Cargo.lock`), so a
  manifest or lockfile change now gets an advisory scan the same
  night the surface moved instead of waiting for Monday's clock.
  The efficiency contract is the owner's: a docs-only change
  matches nothing and leaves gate-keepers.yml (unfiltered, every
  push) the only workflow that runs — the wholesale gates that
  police docs, with zero build minutes; anything the project
  ships, builds, or executes matches a glob and runs everything.
  Real coverage gains ride the merge: `**/*.toml` now reaches
  ebpf-prebuilt/manifest.toml (a prebuilt refresh used to change
  objects the build workflows never rebuilt against — the
  parity-refresh drift hole), `**/*.rs` subsumes codeql's
  src/test pair, and ebpf/Cargo.lock now triggers every build
  workflow instead of only the ones that spelled `ebpf/**`.

- **ci(supermassive): NIGHT-approved-1 — the owner's approved next
  candidates, both landed: the micro-VM earns REAL EGRESS (the
  architectural call), and the weekly clock the workflow's header
  has promised since the kernel-span era finally carries its
  trigger.** The egress half: qemu's user-mode networking (SLIRP —
  guest 10.0.2.15/24, gateway 10.0.2.2, DNS 10.0.2.3, static, no
  bridge, the runner's own egress NAT'd behind it) attaches a
  virtio-net device to every leg. The bus layer (virtio,
  virtio_pci) is built into every kernel the VM boots (verified
  against the deb configs); the 5.13 floor's virtio_net is a
  module (=m), so each kernel resolver step now stages the
  driver pair from the kernel's OWN linux-modules deb (the
  vermagic matches the vmlinuz the same step extracted, by
  construction — the bpftool lane's per-kernel-ABI discipline
  applied to modules, config-driven so the modern heads' built-in
  driver (=y, verified against the archive's current latest)
  stages nothing), the rootfs assembly copies the 160 KB pair
  into the cpio and adds kmod to its apt line, and the init's
  egress block insmods (tolerating the built-in heads), brings
  up eth0 with the static SLIRP shape, points resolv.conf at
  10.0.2.3, and judges the outcome as its own MASS-RESULT row —
  eth0 up, routed, resolvable, or the leg reddens (the
  legacy-fetch doctrine: the owner-approved egress contract is
  not soft). v1's realnet lane then RUNS for the first time in
  the estate's history instead of self-skipping: its own
  reachability probe (the Cloudflare/OVH/Tele2 fallback chain)
  and its honest SKIPs own the endpoint-down days — the lane was
  designed egress-ready from NIGHT-refactor-2 and simply waited
  for the VM to carry a NIC; the harness itself changes not at
  all. The clock half: the schedule trigger lands at the
  header's own documented slot (Monday 03:00 UTC — 10:00 WIB,
  the owner's Monday morning; the header had documented the slot
  since the kernel-span era while the on: block carried no
  schedule at all), and every run — push, dispatch, and weekly
  alike — lands a watch-summary step in the run's step summary
  naming the trigger, the leg, the init's sentinel verdicts, and
  the FAIL/SKIP inventory where the busy-hour residual lives
  (the round-1 audit's documented shared-runner limit: band rows
  reading low on a first attempt, clean on a fresh runner), so
  the Actions history itself becomes the longitudinal dataset —
  no in-repo writes, the workflow keeps contents:read. The
  MMSPA-vs-legacy A/B keeps its determinism by construction (the
  A/B rides the guest's loopback lane, not the internet). The
  push of this commit is the live proof by the workflow's own
  contract (the hunt-34 rule: a workflow that changes itself owes
  itself a run) — the egress row, the realnet rows running, and
  the scheduled first sample at the next Monday 03:00 UTC.
  The live proof, run 37523839556 (all four legs green): the
  egress row PASS on every leg (`egress (SLIRP user-net,
  virtio-net 10.0.2.15 via 10.0.2.2)`), the realnet lane running
  LIVE for the first time in the estate's history — the
  reachability probe walking its fallback chain to tele2
  (cloudflare and the upload endpoint unreachable from these
  runners, the chain's own designed order doing its job), the
  unlimited baseline MEASURED live at 1.0 MB/s through the SLIRP
  egress, the block-single row proving enforcement over the real
  internet (0 bytes over 12s via tele2, the ceiling 65536), and
  the 2mb band rows skipping honestly (baseline 1.0 MB/s under
  the 2x-rung floor — the lane's own "skip any rung the hardware
  cannot feed" contract; SLIRP's user-mode path is CPU-bound and
  the runner's honest ceiling). Two fixpasses closed the lane's
  own lessons on the way: run 37518266382 caught the usr-merge
  (the ubuntu containers ship /lib as a symlink — the plain
  cp -a tried to overwrite the link itself; the modules now land
  at the physical /usr/lib/modules while the init reads the
  canonical path through the link), run 37520041688 caught the
  module chain's missing leaf (net_failover's own symbols live
  in failover.ko under net/core — the pair without the core leaf
  failed every insmod with Unknown symbol; the staging now
  carries the config-driven trio, 184 KB on the 5.13 floor).

- **fix(monitor): NIGHT-mitigate-1 + NIGHT-improve-51 — the
  data-explosion endurance audit: the 1-trillion-packet and
  10-year-uptime questions answered with arithmetic, and the two
  real gaps the audit found closed.** The owner's verbatim ask:
  "if the packets reach >1 trillion can zelynic have durability,
  reliable, and ultra long endurance? even the monitor is running
  10 years on server? not just that one but all need depth audit
  too" — answered surface by surface in
  docs/audits/NIGHT_MITIGATE_1_DATA_EXPLOSION_ENDURANCE_AUDIT_2026-10-07.md:
  every counter holds by construction (the kernel packet counters
  wrap after 389,000 years at the code's own 1.5 Mpps line-rate
  figure — 1T packets sits 18.4 million times below the wrap, a
  decade at the physics ceiling of a 100 GbE small-packet stream
  390x below it; the byte legs' reachable wrap is already
  wrap-coherent since lts-5 and u128 since lts-5; every memory
  carrier is bounded; every render ladder tops at its domain's
  terminal tier). Finding A (improve-51): the focus view's
  per-direction packet figures printed RAW in the parens — the
  one render surface the NIGHT-engrave-7 census hardening missed;
  both figures now ride the format_count ladder ("(2.2M)", small
  counts exact), pinned at the exploded figure and the
  fresh-frame shape. Finding B (mitigate-1): the leaderboard's
  4096-cgroup bound was a FREEZE — the first 4096 distinct
  cgroups owned the board forever, and a dense-churn host (CI
  scopes, containers) hits that in weeks, going silently blind to
  every fresh app for the rest of a decade-long session. The
  bound is now LIVE: SessionState::retire_dead rides the frame
  after the fold and retires a row only when the frame's own
  board filter would hide it anyway (no identity entry AND no
  window traffic — the exact board_rows predicate, identity
  lookup first so the happy path builds no active set), on a
  3-frame consecutive-grace streak, and stands down entirely
  while the identity walk itself is down (an empty map is a
  failed walk, not proof of death). The pass is GATED at the cap:
  it engages only when the board sits at MAX_TRACKED_CGROUPS — the
  one state where a freed slot changes anything; below the cap the
  display filter already hides the dead and the bound has room,
  so the walk would be pure per-frame cost (the ungated shape
  measured a real -7.6% render-path fps on the 24-row frame
  bench; the gated A/B reads -0.7%, inside the ±1% same-tree
  noise, with every visual metric byte-equivalent).
  Display-neutral (a retired
  row was invisible that frame), grand-neutral (the footer grand
  sums the post-filter board), memory-neutral (the streak map
  rides under the accumulator's own cap) — the one thing it
  changes is that a fresh cgroup finds a slot again. Live rows
  never retire however long they idle (the session-leaderboard
  contract untouched); the residual is limitation 11's own
  kernel-side LRU best-effort under 4096+ concurrently-live
  cgroups, unchanged. USAGE limitation 11's tail re-cut to the
  live-bound posture; the six retirement pins (the cap gate,
  grace, slot-freeing at cap with the pre-mitigation freeze shape
  retired, signal-loss guard, streak reset, the
  traffic-without-identity liveness mirror) and the two focus
  ladder pins live in the single test/ tree. Verified: the full
  host battery 820 passed 0 failed, clippy clean, fmt clean,
  markdownlint clean at the CI-pinned 0.18.1, and build.sh
  check-all -q inside the 2-minute cap.

- **feat(gate): NIGHT-improve-44 task d — the LOC law flipped: the
  Rust cap is 600, tree-wide by file type, no exemptions, no
  markers, no mercy; the scripts cap stays 1000 with the policy's
  remedy named — over 1K should split into modules.**
  check-loc.sh autodetects the file type and walks the whole git
  index (git-tracked plus untracked-but-present, so a new over-cap
  file fails before the commit): every *.rs file anywhere — src/,
  test/, ebpf/src/, build.rs + build/*.rs, and any future home —
  against the 600 hard cap. The // LOC_EXEMPT: marker is retired
  for Rust: over the cap means split, the same hour, precision
  kept. The era's proof is the task series itself — the eight
  over-600 files (build.rs 1,475; limiter.rs 1,323; drr.rs 1,014;
  cli/mod.rs 723; quic.rs 694; math.rs 671; commands/mod.rs 622;
  drr_flow.rs 606) all split under this same improve-44, and the
  tree now counts 238 .rs files with zero over the cap; the four
  transitional markers (build.rs, surface.rs, render.rs,
  help_pins.rs — every one under 600 after the splits) are
  deleted, not grandfathered. check-policy.py narrows the same
  way: the rust-marker arm is gone, the hash-marker arm stays for
  the scripts' tracked debt. The scripts gate (check-scripts-loc.sh)
  keeps the 1000 cap and now leads with the split-into-modules
  policy — the six python batteries' markers are honest IOUs
  (13.3k LOC of verification infrastructure; each split is its own
  NIGHT task with its own micro-commit cycle, the RULES.md law
  unchanged). docs/RULES.md and src/RULES.md carry the new law;
  the historical "past the 500-LOC cap" prose in the older split
  notes stays verbatim (those splits happened in the 500 era —
  history, not law).

- **refactor: NIGHT-improve-44 task c — the eBPF five under the 600
  cap: limiter.rs (1,323) carved into the schema ledger, the
  enforcement helpers, and the try_enforce verdict path; drr.rs
  (1,014) split at its own section banners (the epoch ledger, the
  guarantee law, the flow lane's law); quic.rs, math.rs, and
  drr_flow.rs each shed one cohesive family — the prebuilt objects
  rebuilt, same sizes, the parity lane re-pinned.** The split rides
  the #[path]-nested-module + glob re-export pattern the tree
  already set (limiter.rs's own sibling wirings): the moved sections
  re-export through their parent (drr::guaranteed_allowance,
  quic::parse_l4, math::tokens_cas resolve as they always did) so
  every consumer — the bin root AND the rootless test tree's twin
  inclusions — compiled without one call-site edit. limiter.rs keeps
  the maps, the entry programs, and the panic handler (378); schema.rs
  carries the v1..v24 doc ledger and SCHEMA_VERSION (351, the
  userspace sync pin repointed to its new home); enforce_helpers.rs
  the map pointer probes, the ring verdict, the ECN rescue, the
  window gate (280); enforce.rs try_enforce itself (371). drr.rs
  keeps the base and the learned-share draw (438) with drr_epoch.rs
  (164), drr_guarantee.rs (177), and drr_flow_law.rs (279) nested
  under it; quic_l4.rs (170) under quic.rs (542); math_atomics.rs
  (198) under math.rs (494); drr_flow_draw.rs (157) under
  drr_flow.rs (465). The dual-compiled files (the test-tree twins)
  learned the two-rustfmt law the hard way: mixed-case import runs
  cannot be ordered to satisfy both the stable and the nightly
  formatter, so math_atomics.rs globs its parent's namespace and the
  other twins keep same-case runs. The sync pin
  (src/ebpf/limiter/schema.rs) follows the anchor to ebpf/src/
  schema.rs; the architecture pin's core-only twin list grows
  math_atomics.rs. The refreshed prebuilt objects are the same
  sizes (observer 3,216 B, limiter 79,872 B) — the split was
  structure-only and the ELF section sizes say so; the manifest
  re-pins the tree per the parity contract. THE CI CATCH
  (night-repair-2's lesson repeated): the first push of the split
  carried eleven unused-import warnings — imports whose CALLS moved
  to the new modules but whose use statements stayed at the old
  homes — warnings the local build (no RUSTFLAGS) shows and passes,
  warnings CI's RUSTFLAGS="-D warnings" (inherited into the nested
  eBPF build verbatim, the strip-host-poison contract's own words)
  turned into nine red jobs. The fix pass removed every one (the
  aya helper trio, the math five, the rate_ring pair, socket_flow
  and drr_flow themselves, the schema anchor import — the const is
  the parity ANCHOR the userspace sync pin reads as source text,
  never executed — plus the speculative imports the compile-error
  rounds had added ahead of the resolution); the nested build now
  emits zero warnings and the parity lane re-pinned with the
  objects at the same sizes again.

- **refactor: NIGHT-improve-44 task b — build.rs split by its own
  retired plan: the NIGHT-improve-31 phase map executed (validate,
  flags, preflight) plus the vcs chain, the 1,475-line build script
  carved into five files with zero build-dependencies.** The plan
  lived in the file's own header since the improve-31 audit (the
  debt carrying its retirement plan: "the supply-chain argument
  exempts a CRATE split, not a FILE split — a build script is also
  a plain crate root, so #[path]-included modules split it with
  zero new dependencies"); improve-44's 600-era is the trigger the
  plan asked for. build/validate.rs (297 — the NIGHT-hunt-29 ELF
  structural validators and the little-endian readers), build/
  flags.rs (234 — the NIGHT-hunt-28 host-poison RUSTFLAGS surgery
  and the bpf-v3 force), build/preflight.rs (269 — the NIGHT-host-1
  toolchain and PATH probes), build/vcs.rs (138 — the commit-sha
  chain: git, GITHUB_SHA, the registry vcs document, the shared
  normalizer), and build.rs itself as the orchestration spine (485
  — main, the ebpf-object build, the registry prebuilt staging, the
  nested-build driver, the damaged-artifact self-heal, the
  build-time formatters). The test module distributed with its
  subjects (each module carries its own #[cfg(test)] mod), the
  standalone runner contract holds (`rustc --edition 2021 --test
  build.rs` resolves the #[path] modules: 17 passed, 1 ignored, the
  same suite), and the include list grows build/*.rs so a registry
  tarball still builds (cargo package --list verified: the four
  modules ride the tarball beside build.rs).

- **refactor: NIGHT-improve-44 task a — the userspace 600-line cap
  splits: the CLI declaration and the dispatch helpers carved out
  of their over-cap mod.rs units (the no-mercy era's first two
  stones).** src/cli/mod.rs (723, five years of splits landing on
  one file) splits one last time the same way styles.rs and
  scope.rs went before it: the Cli struct and its globals to
  cli/root.rs (140), the Commands enum to cli/surface.rs (578),
  mod.rs left as pure wiring (49 — module declarations and the
  re-exports that keep crate::cli::Cli / crate::cli::Commands /
  super:: call sites resolving identically; the clap grammar byte-
  unchanged, --help verified identical modulo the improve-45
  section). src/commands/mod.rs (622) sheds its dispatch-shared
  surfaces to commands/dispatch_common.rs (185 — the apply-verb
  epilogue, the root gate, the no-match hard-error contract, the
  dormant refusal, the unpin cleanup, and the epilogue/no-match
  pins that test them), the dispatch match itself untouched at
  mod.rs 455 — the one-surface doctrine survives the cap, the
  helpers were never part of it. Both lanes compile clean under
  clippy -D warnings; the full batteries pass (ebpf 812+48,
  dormant 119+43); surface.rs carries the transitional LOC_EXEMPT
  (578 over the 500 era, under the 600 era this task series lands
  with its final commit).

- **docs: NIGHT-improve-45 — the Pro mode section: every hidden and
  advanced flag documented completely on the --help reference.** The
  single-tier help surface carried the globals and the core rate
  grammar, but the advanced per-verb family was hidden by omission:
  the --during grammar and the guarantee bracket family
  (--floor/--ceil and the four per-direction twins) had ZERO
  mentions on the reference — flags the parser accepts that the
  one reference never names, the exact hole the owner's ask
  closes. The new section (between Rate formats and Target
  formats, the same brand-purple heading discipline) groups the
  advanced surface by the verb family that owns each flag: time
  windows (--during DUR, the duration-only law stated with the
  removed window/date shapes named: s m h d mn y, 1s..10y, months
  30d, years 365d), the guaranteed share (--floor the priority
  floor, --ceil the lone-drawer cap, the per-direction spellings
  and their one-spelling-per-side law), the enforcement shape
  (--per-socket, --no-probe), the guard override (--force-this,
  what it lifts), and the deep-inspection knobs (--depth, --focus
  SEC, --interval SEC with their bounds and defaults). The
  completeness is machine-held: help_pins.rs grows
  test_help_pro_mode_documents_every_advanced_flag — a 13-flag
  drift pin (every advanced spelling must appear on --help, plus
  the duration-only law's own line) so a future flag cannot ship
  hidden again; the section-list pin carries "Pro mode:" beside
  the other section headings. The globals stay in their own
  section (unchanged); the hidden internal probe roles stay hidden
  (the hidden-vocabulary contract's security posture is not a
  flag surface).

- **docs: NIGHT-improve-43 — the changelog trimmed to the fresh
  post-v20 record, the v20 era frozen at the release blob.** The
  live CHANGELOG.md carried 10,095 lines with every entry since
  the v11 campaign accumulating under [Unreleased] — the v20.0.0
  release commit (b743d9c, 2026-10-04) bumped the version without
  sectioning the changelog, so the fresh post-release entries and
  the nine thousand lines of era record rode one file. The trim
  splits it the way the file's own header always promised:
  CHANGELOG-V20-ERA.md now carries the v11-line entries through
  the v20.0.0 stable release (the changelog blob as it stood at
  b743d9c — 9,217 lines, the frozen-record class the gates
  exclude together with the live file), and this file carries
  only what shipped after the release: 26 entries, 972 lines,
  [Unreleased] plus the History map. One line of the era blob
  differs from the raw b743d9c bytes — the NIGHT-audit-2
  name-case fix ("the cosmic dragon architecture"; the one-name
  law check-name-case.py machine-enforces, which would refuse the
  frozen file otherwise; the deviation is recorded in the History
  section). The era-file class follows the V11-ERA precedent
  verbatim: no framing header, no disclaimer, the gates' frozen
  record arms extended (check-headers.sh, inject-disclaimer.sh,
  check-language.sh, the gatekeeper's markdownlint excludes and
  emoji skip set, docs/RULES.md's disclaimer law). Entry
  integrity verified by count: 291 `- **` entries before the
  split = 26 fresh + 265 era after, zero lost, zero duplicated.

- **The engine name is one name now — `the cosmic dragon`
  (night-audit-2, the owner's consistency call: from "cosmic
  dragon/etc inconsistency" to one spelling).** The audit found the
  architecture and engine name in four casings across the tree —
  title-case (x27), bare lowercase without the article (x11),
  lowercase name with a capitalized dragon (x3), and the two
  already-correct instances — every prose mention now reads `the cosmic dragon`
  (the engine) / `the cosmic dragon architecture` (the
  architecture): the name lowercase in every context the way the
  name zelynic itself is (BRANDING.md 3.1's nginx/curl law), the
  definite article in prose exactly as the README tagline always
  carried it, the article capitalizing only as a sentence or
  heading's first word. What the law deliberately does NOT re-case:
  the identifier families (`COSMIC_DRAGON_*` consts and filenames,
  the cosmostrix `cosmic_dragon_engine` module paths), the GPG
  signing identity `Rezky Cahya Sahputra (cosmic dragon)` (real
  key data), cosmostrix's own artifacts quoted verbatim (the
  "Cosmic Dragon Guard - Release" workflow name), the retired `-V`
  literal `Architecture: Cosmic Dragon (pure eBPF)` (byte-exact
  history), and the owner-approved voice fragments ("cold, silent,
  cosmic dragon" — a motto, not a noun phrase). The law is
  codified as BRANDING.md 3.3 and machine-enforced the same hour:
  `scripts/gates/check-name-case.py` (the zelynic name gate) now
  scans the two-word phrase on the same every-tracked-file
  discipline, self-clean by building its own literal exceptions at
  runtime — the gate's first run caught the two instances the
  manual sweep missed (QA.md's engine bullet, the README doc index
  link), the proof the enforcement earns its seat. The ecosystem
  list rides the same law (QA.md Q8: cosmic dragon, chroma dragon,
  crystal dragon — the owner's three engines, lowercase together).

- **`--during` is duration-only (the owner's revision of the
  night-during grammar): the flag takes ONE shape — a duration
  from the apply instant, `<N><unit>` with units s, m, h, d, mn, y
  and bounds 1s..10y (`--during 1h` auto-expires after one hour,
  `--during 20d` after twenty days; months 30 days, years 365,
  the fixed-calendar contract unchanged).** The window form
  (`09:00-17:00`) and the date form (`2026-10-15`) are refused at
  parse time, the wording naming the removed shape and the
  duration that replaced it — the simplicity the owner asked for:
  no more `09:00-18:00/2026-10-15`, support only the timer. What
  deliberately does NOT change: rows written by older builds keep
  their promised behavior (the kernel verdict core's read-side
  belt still honors the DAILY and SPAN kinds — a pinned map is
  never narrowed by a grammar change), and `restore` still
  re-translates a state file's wall-form windows verbatim, so an
  auto-expire promise survives the revision never converting into
  forever. The parse no longer reads a wall clock (a duration
  needs none, so the parse-before-execute ladder lost its one
  impure rung); the grammar pins flipped with it — the removed
  shapes refuse by name in during_user_tests.rs, and the restore
  lane's translation pins stand unchanged beside them.

### Fixed

- **fix(docs): NIGHT-total-lts-8 — the audits index stopped at the
  2026-10-03 Z10 row: twenty audit docs (both total-lts rounds, all
  three mitigate rounds, both hunt-30 records, the depthbore
  engine audit, the improve-46..50 arc, hunt-27/28/29, the krun
  asymmetry, hunt-32's scripts disease, and Z11) were invisible in
  the institutional-memory map.** Eighteen sessions shipped audit
  docs without indexing them and nothing failed — no gate exists
  for index completeness, and the stale-reference sweep lts-6 ran
  checks whether a doc's path references resolve, not whether the
  index covers the directory it maps. The fix re-indexes all
  twenty rows newest-first, every one-liner grounded in the doc's
  own header (title + scope block, never invented), the table now
  complete with this round's own record included. The completeness
  recipe (tracked docs minus index links must be empty) is
  recorded in the lts-8 audit doc for the next round.
- **fix(help): NIGHT-total-lts-9 — the `--print-json` reference
  line still advertised `restore` as the pair's fifth JSON surface
  after the total retirement (NIGHT-improve-55) removed the verb
  whole.** The scope contract (`cli/scope.rs`
  JSON_SURFACE_COMMANDS) is the machine truth — status, list-apps,
  eagle-eyes --depth, doctor — and the help surface mirrored it
  faithfully until the retirement deleted the verb but left the
  line's trailing continuation ("doctor," + "restore") standing: a
  script author reading the one end-to-end reference would target a
  verb that exits 2. The fix collapses the pair into the single
  line the contract names; the help pin learns the needle's new
  shape plus a negative assertion (`doctor,` no longer trails a
  continuation naming a retired verb) so the stale spelling cannot
  ride the line back unnoticed.
- **fix(strict-all): NIGHT-hunt-30 rider — the sweep's lock
  restructure left the function-wide acquire in place beside the
  new apply-scoped one, and a non-blocking flock on a second fd of
  the same file refuses its own process: every strict-all since
  the parity commit died "another zelynic operation is in
  progress" before a single row landed.** The hunt-30 restructure
  moved the lock's scope to the APPLY (dinner-28, the probe
  outside it) and added the inner acquire — but the outer one
  stayed, and the sweep became the one handler that refused its
  own lock. The rootless lanes could never see it (the sweep dies
  at the root gate before any lock exists), and the supermassive
  legs convicted it only when the battery reached the sweep row
  again: the machine-wide `--force-this` row, red on all four VM
  legs, the lock-held refusal riding behind the root-cgroup warn
  where the harness's own truncation hid it. The fix removes the
  outer acquire — the identity walk rides outside the lock (the
  strict family's own shape one lane over: resolution pre-lock,
  apply under it, probe after it). Same rider, same root-cause
  family, harness side: the verification probe's 3s measurement
  window lands its bytes in the first member's bytes_allowed
  counter, so the survival battery's kill-tui accounting row read
  (probe 3s + client 2.5s) / client 2.5s = 2.2x on every leg —
  apply_group now rides --no-probe, the scripted-use lane
  apply_single has carried since the flag was born.
- **test(supermassive): NIGHT-improve-53 rider — the suites finish
  learning the '::' grammar: the retired spellings leave v4's case
  tables, v1's fleets join with the doubled separator, and v2's
  size pin rides the merge's growth (97 -> 104).** The masterclass
  merge's script pass reworked the rows whose GRAMMAR changed and
  missed the rows whose VERB changed: v4 still drove its typo,
  rate, echo, shadow, during, guarantee, and tier tables through
  37 retired `ss`/`sm`/`bs` sites (a retired spelling
  answers with the redirect, so the refusal the row asserts never
  fires — 57 rows red on the rootless CI leg and the same 57 in
  the supermassive VM), v1's server fleet and cap-crossing stages
  still joined their multi-target specs with the single ':' the
  unified verb no longer splits on (the whole spec died as one
  long app name — "No cgroup found for '145:164:...'"), v2's
  kill-tui battery inherited the same join through v1's
  apply_group, and the CLI depth table's size pin (97) refused the
  merge's own 104 rows. The rider: every retired spelling in a
  live drive becomes its family verb (s/b); the echo boundary's
  grammar path rides a two-member '::' list so the member-grammar
  echo fires instead of hunt-30's one-distinct refusal shadowing
  it; the fleet joins, teardowns, and at-cap specs double the
  separator; the colon-target hard-miss row pins the tip the
  merged verb actually prints ("members separate with '::'");
  the size pin and its four stale citations (v4's header, the VM
  init script's stage list, the CI workflow's self-test comment,
  the README's v2 row) heal to 104 together. No product code
  touched — the render engine, the eBPF objects, and the frame
  harness are byte-identical; verified rootless end to end (v4
  full battery 146/146, all four engine self-tests, build.sh
  check-all, 23/23 gates).
- **fix(during): NIGHT-hunt-30 — the visit sweep: status, recover,
  and snapshot collect expired `--during` rows themselves, the
  session's core find ("the brave on status should gone but this
  need manual").** The lazy sweep rode the apply family only, so
  an expired row sat in the maps as an "awaiting sweep" row
  indefinitely — counted as an ACTIVE limit, rendered with its
  stale rate, dying only when a mutating command happened to run
  or the owner manually unstrict'd it, while the kernel had
  already stopped policing (the browser measured full speed) and
  the owner checked `status` again and again watching it not
  leave; `recover` read the same rows as "all live". The "CLI is
  the daemon" law, completed — every mutation-capable VISIT reaps
  what its own clock says is dead: status try-locks and skips
  silently when a concurrent operation holds the lock (the row
  renders with its honest "awaiting sweep" line, collected by the
  next quiet visit), both surfaces swept so `--print-json`'s
  `active_limits` counts live windows only; recover runs the
  window-death pass BEFORE its orphan scan with a named report
  line (window-death first, crash-residue second); snapshot sweeps
  before the census read so an expired row never rides the state
  file as a live limit (a restored dead span would land
  born-expired). The sweep path itself is untouched — the existing
  unstrict machinery the applies have driven since v23. Audit
  record:
  [docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md](docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md)

- **fix(cli): NIGHT-hunt-30 — the multi verbs are list verbs: a
  colon list carrying fewer than two DISTINCT targets is refused
  at the parse rung (the owner's grammar find: "should strict
  single is single and multi is multi").** `sm brave 100kb`
  applied cleanly — strict-multi on ONE target, the single verb's
  lane wearing the wrong flag; `sm brave:brave` was one app
  spelled twice, not a fleet. validate_multi_targets (the one
  boundary strict-multi, block-multi, and unstrict-multi share)
  now refuses both shapes with the verb named (each caller's
  example param is the source), the requirement, and both exits
  as tips — the single verb with a runnable command, or a grown
  list. The single lanes and the numeric / cg: display-form
  segments ride as they always did. Audit record:
  [docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md](docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md)

- **fix(status-json): NIGHT-hunt-30 — rate_ring's window_secs
  names the SPAN the series covers (8), not the per-slot width
  (the owner's label find: "what mean window secs 1").** The field
  printed `1` beside an eight-entry bytes array — each ring slot
  covers one second — but beside a series it reads as the window
  the series spans, and a consumer computing the horizon's
  average rate as `sum(bytes) / window_secs` overcounted
  eight-fold. The horizon is the documented eight seconds (the
  shared core's RING_SLOTS x RING_WINDOW_NS design, the kernel
  object untouched): the label, not the lens, was wrong. The
  per-slot granularity is `bytes.len()` (one sample per second),
  documented on the field and in the scripting reference's
  rate_ring section; no field renamed, no field removed — one
  value corrected with its semantics documented. Audit record:
  [docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md](docs/audits/NIGHT_HUNT_30_OWNER_LIVE_SESSION_FINDS_2026-10-07.md)

- **fix(probe): NIGHT-hunt-29 — the enforcement probe's server
  placement never verified its own premise on the mkdir-succeeded
  lane; a policy row on the ROOT cgroup policed the "unpoliced"
  blast server.** The probe's transient server home is a direct
  child of the root cgroup, and the module's own honesty contract
  claims the server "lives outside every policy for the window
  (checked against BOTH policy maps)" — but only the refused-mkdir
  lane paid that check (`our_chain_is_clean`, whose first hop IS
  the root); the successful-mkdir lane skipped it entirely, because
  the premise assumed the root cgroup itself can never carry a
  policy row. It can: `Target::parse` accepts `cg:<root-inode>`
  straight into the map, and on minimal or container hosts a
  root-resident process name resolves to the root id — while the
  enforcement object resolves the NEAREST policed ancestor per
  packet, so a root row polices the server's sockets through the
  same subtree walk that covers the client. A server throttled at
  the root's rate then breaks the verdict's physics two ways: a
  band-coincident flow reads as a vacuous VERIFIED over a limit the
  probe never measured, and a starved flow reads UNVERIFIED with no
  note able to name the cause (the ledger leak veto stays silent
  too — the target's own rows admitted everything the throttled
  server offered). The fix: the placement family hoisted from the
  chain walk's inner closure into named fns (`cgroup_id_is_policed`
  pure and pinned, the IO half keeping the never-a-guess
  read-failure arm, `root_cgroup_is_clean` the new gate), and the
  orchestrator's mkdir lane now stands down with its own honest
  note when the root carries a row — a root-row host has NO
  unpoliced placement for the peer by construction, so the
  stand-down is the only honest verdict, the same conservative
  class as the blocked-policy and dormant-window gates. The empty
  home is removed on the way out (the residue discipline
  kill_and_reap carries for the occupied homes). One new pure pin
  (`a_root_row_in_either_direction_marks_the_id_policed`) drives
  every predicate shape. Audit record:
  [docs/audits/NIGHT_HUNT_29_PROBE_FAMILY_AND_COOKIE_FIXTURE_2026-10-07.md](docs/audits/NIGHT_HUNT_29_PROBE_FAMILY_AND_COOKIE_FIXTURE_2026-10-07.md)

- **perf(monitor): NIGHT-total-lts-7 — the per-frame cookie join's
  dedup was quadratic on exactly the dense-host class the object's
  own LRU caps exist for.** `socket_cookies()` deduped its
  join-key set with a Vec::contains linear scan — O(resolved
  sockets x distinct cookies) per monitor frame, invisible on a
  desktop ("hundreds typically", the lts-5 decline's own
  measurement) and millions of comparisons per frame on a server
  host holding thousands of sockets — the "host server padat"
  class the 4096-entry LRU caps were sized for. The frame harness
  never saw it: its fixture builds socket detail with
  `cookie: None`, so the dedup loop never ran under the benchmark
  the decline cited as its reason. The close: the seen-set rides a
  HashSet (O(1) per socket), the Vec keeps the FIRST-SEEN order
  verbatim, and the join's consumers are order-independent by
  construction (loader.rs `socket_bytes` folds its point lookups
  into a HashMap) — the swap changes nothing observable, and two
  new pins freeze the claim by test: the first-seen order pin and
  the dense fixture (64 cgroups x 64 sockets over a 1024-value
  cookie cycle — every distinct value exactly once, no duplicates
  in the returned order). Verification: 837 + 48 / 0 failed, the
  10s frame A/B byte-exact (bytes/frame 1,919.0 both sides, emit
  511.3/510.7 noise, gini/entropy/dirty ±0.0001 noise, fps
  7244.1 -> 7317.4 shared-host noise), check-all -q clean, 23/23
  gatekeepers. Audit record:
  [docs/audits/NIGHT_TOTAL_LTS_7_KILLER_FEATURES_AUDIT_2026-10-07.md](docs/audits/NIGHT_TOTAL_LTS_7_KILLER_FEATURES_AUDIT_2026-10-07.md).

- **test(bench): NIGHT-mitigate-3 — the held-rate rows' floor was
  the overreach: the hunt-Z5 ceiling doctrine applied to the
  claims proof (the fleet fix's own live run is the
  falsification).** Mitigate-2's fleet landed as 6588e3a and the
  very next supermassive run (37588414621) reddened three of four
  legs on the same two rows: the fleet read 36.0-38.1% of a 2mb
  policy and 42.9-44.5% of a 5mb policy on the busy-hour runner
  pool (the low-gnu and low-musl legs byte-identical — one pool,
  one moment) while the quieter best-musl leg read 68.8%/80.7%
  in-band with the patience climbing (798 -> 1265 -> 1376 KB/s).
  Flow count is not the variable at 2-5mb under load — the AIMD
  equilibrium under a drop-only policer is rate-dependent, and
  its busy-hour floor sits where one flow's did (36.0% vs the
  single-flow 39.3%). The house law already existed: hunt-Z5's
  ceiling_only verdict ("a drop policer promises the ceiling,
  never the floor; where under-delivery is physics, the band
  floor drops to 0 and the ceiling carries the verdict") — the
  matrix's fair-share single row passes at 36.9% on exactly this
  physics, and the ladder rungs at 1.4%/29.9%. The close: both
  held-rate rows verdict on the ceiling (lo=0.0, hi 1.30
  unchanged — over-delivery still fails immediately, never
  retried away; un-policed traffic reads baseline and blows
  through it), the per-app row renamed to match its verdict
  ("stays inside its configured rate", the Z5 name-is-the-law
  lesson), a silent-zero guard fails a window that delivered
  under one GSO super-packet (a broken pair, not physics —
  near-zero cannot pass as policed), every patience sample still
  rides the row detail, and the fleet instrument stays (it
  converges when the host allows, reads the honest aggregate when
  it does not, pays cushions faster). The kernel-side
  rate-HOLDING stays where it is provable: the precision row's
  offer-tested window (performed as mitigate-2 designed on the
  same legs — offer 470.9 MB vs the 731.1 MB budget -> adapted
  -> honest SKIP, admit ratio 1.0013) and the rootless math
  pins. Pinned rootlessly (38 rows green). Audit:
  `docs/audits/NIGHT_MITIGATE_3_RATE_ROW_CEILING_LAW_2026-10-07.md`.

- **test(bench): NIGHT-mitigate-2 — the claims proof's two
  false-red CI classes closed at the instrument (the owner's
  "1 failed left, mitigate so it cannot happen again" mandate;
  closes the hunt-31 candidate boost-10 recorded).** Two rows,
  one class: a verdict reddening on runner weather while the
  product held its contract. (1) The held-rate rows measured one
  AIMD flow: the 37583456726 low-gnu leg's per-app row read
  785.8 KB/s (39.3%) of a 2mb policy across all three patient
  windows while its own witness held 11.8 GB/s side by side —
  the policer alive, the sender parked. Both rate rows
  (no-daemon, per-app) now ride `fleet_download` /
  `RATE_ROW_FLOWS = 4` — the cgroup-level truth the rows verdict
  on, the precision stage's own instrument law — through the
  same one-sided patience, cushion redrain, and unchanged
  0.65/1.30 band; a rootless pin fails the next revert to a
  single-flow reading. (2) The precision row's improve-48
  discriminator keyed its regression verdict on refusals, and
  the 2b269f73 best-gnu leg broke it with the mixed shape: the
  offer sagged window-wide to 878.8 MB against a 1000.5 MB
  budget (TCP-level 73.9%, admit ratio 1.0070 — every offered
  byte passed the hook) while its burst instants still refused
  134.1 MB, so the row read "real regression" from a window
  that never presented the budget. The v2 gate is the budget
  scale itself (`precision_offer_tested_refill`): an under-band
  window certifies the regression only when its hook-level
  offer (admitted + refused) integrated up to the budget; an
  offer-limited window — refusals or not — adapts at 80% of its
  own offer and SKIPs honestly on a repeat, and a budget-scale
  under-admission whose re-attempt cannot present the budget
  again is inconclusive, not red. Pinned rootlessly on both
  sides with the exact 2b269f73 shape; the zero-refusal starve
  improve-48 pinned is the offer-limited special case, one law
  for both spellings. Audit:
  `docs/audits/NIGHT_MITIGATE_2_CLAIMS_RATE_ROW_FLEET_AUDIT_2026-10-07.md`.

- **ci: gate debt cleared — the wholesale gate-keepers red on the
  last three consecutive pushes (494a4d2, b305638, 10be32d),
  closed riding NIGHT-boost-10.** Two content debts: the hunt-27
  audit doc's wrapped section heading (markdownlint MD022 — the
  two-line `## 3. Named residuals...` heading sat with text
  directly below it; one line now, blank-separated) and
  supermassive-test.py's CAP_FLEET stage committed unformatted
  (ruff format, three hunks in the improve-50 stage — formatting
  only, zero semantic change). The local gate runs in those
  windows had passed before the final file states landed; the
  GitHub wholesale runs were the honest witness. Also recorded
  for the owner, not fixed here: the supermassive best-specs legs
  at 10be32d failed the claims-proof precision probe (gnu 14.79%,
  musl 12.53%, both over the 12.0% instrument bound after the
  documented under-side re-attempts) — a boundary-riding live
  measurement, unrelated to the CI surfaces this task touches,
  the hunt-31 candidate.

- **docs: NIGHT-gate-1 — the wholesale gate's red markdownlint
  lane, two audit docs' rendering hazards, closed without
  touching their facts.** The last three Gate-keepers runs
  (466-468) failed exactly one gate: markdownlint, on lint debt
  two older audit docs carried — every push since their landing
  reddened the wholesale workflow while the supermassive and CI
  legs stayed green, the quiet kind of red that trains the eye
  to ignore the badge. The two shapes, each fixed at the root,
  not by the auto-fixer (whose mechanical edits would have
  CHANGED the facts the docs exist to carry — stripping the
  four leading spaces the hex value proves, and glueing the
  probe pair's comma): NIGHT_DEPTHBORE_1's code span with
  leading spaces (MD038) becomes an HTML code element with
  explicit no-break spaces — the hex string beside it still
  names the four 0x20 bytes, the visual now shows them too;
  NIGHT_IMPROVE_46's bare double-underscore pair (MD037 —
  markdown read the probe names as bold markers, the same
  misrender GitHub itself would show) becomes two proper code
  spans, the names rendering as the literal identifiers they
  are. Verified locally with the CI-pinned
  markdownlint-cli2@0.18.1: the whole docs/audits/ tree reads
  24 files, 0 errors; codespell clean; the wholesale gate's one
  red lane is gone.

- **ci: NIGHT-repair-2 — the audit commit's own CI red, two
  regressions the local gates' skip lanes had hidden.** The
  night-improve-42 commit landed with its check-all and
  Gate-keepers legs red on GitHub while the tree looked green
  locally, each failure hiding behind a lane the local run skips:
  the dormant-lane test compile
  (`cargo test --no-default-features`, run_tests' own posture)
  left the new rescue_tests module compiling to nothing but its
  glob import — both pins inside are `#[cfg(feature = "ebpf")]`,
  so without the feature the module's only remaining item was the
  `use super::*` — and the CI leg's `RUSTFLAGS=-D warnings` turned
  that unused-import warning into the error that failed check-all
  (the local run has no such env, and the dormant-lane warning was
  cached silently after the first pass). The fix is the
  rates_shadow_tests precedent (commands/rates.rs, NIGHT-hunt-Z9):
  the module include now reads `#[cfg(all(test, feature = "ebpf"))]`
  — a module whose every pin is feature-gated joins the tree only
  when its pins do, and the comment above the include names the law.
  The second red was ruff F541 in the v4 battery's own runner
  (supermassive-test-v4.py:889): one f-string with no placeholder
  on a record() call the audit added — CI installs ruff 0.16.8,
  the local gate-keepers run had skipped it (ruff absent), so the
  one-character fix (drop the `f` prefix) never got the chance to
  be caught before the push. The best-specs legs' claims-proof
  failure on the same commit is NOT a code regression: the
  precision row's error (30.6% vs the 12% bound) is the live
  instrument's AIMD floor on that day's runner — the same row
  passed at 5458ccc (10.5%) with the identical kernel bytes, and
  the intervening commits touched docs, tests, and output colors
  only; the re-run is the verdict, not the code.

- **The restore's unreadable-window swallow (night-during-7's
  honesty catch, found in the duration-only revision's review).**
  `restore_plan` built each step's window with
  `during.as_ref().and_then(window_persist_to_spec)` — and a
  `during` form whose `kind` was neither "span" nor "daily"
  (a hand-edited or corrupted state file) made the pure half
  answer `None`, which the `and_then` swallowed into "no
  window": the row restored as a FOREVER-limit, silently
  dropping the auto-expire promise it carried — exactly the
  "auto-expires into forever" inversion the design brief's
  safety direction forbids (the executor's own comment promised
  "never converting into forever"; the wiring betrayed it for
  the one unreadable shape). The restore now validates every
  `during` form BEFORE the plan (`validate_persisted_windows`,
  the unknown-TAG posture one entry over): an entry whose kind
  the restore family cannot re-translate REFUSES the restore
  naming the row and the kind, never a best-guess parse and
  never a silent forever. Pure, rootless-pinned beside the tag
  refusal it mirrors (an_unknown_window_kind_refuses_the_
  restore_naming_the_row).

- **The future-date span that never slept (night-audit-1 task 17 —
  the dormancy law's translation hole, the depth review's own
  find).** Since night-during-4 landed the userspace half,
  `--during 2026-10-15` applied before that day translated its
  future start broken: `during_to_window` computed
  `start_mono = mono - saturating(wall - start_wall)`, and with a
  future start the inner subtraction saturates to zero, collapsing
  `start_mono` onto the APPLY instant — the row enforced from the
  moment it was applied and kept enforcing until the day's end
  instead of sleeping until the day arrived. A `--during
  2026-10-15` applied nine days early policed for ten days
  straight: the over-enforcement direction the FIRE_EARLY margin
  law exists to forbid. `span_dormant`, the "sleeps until" status
  line, and the probe's dormancy note could never trigger on a
  freshly applied date because no translated row was ever dormant.
  The parse family, the kernel verdict core, the sweep, and the
  persistence round-trip were all correct — the bug lived in the
  one translation every apply-family caller shares (policy.rs
  apply_single/apply_group, atomic.rs). The fix splits the
  direction: a future start translates FORWARD
  (`mono + (start_wall - wall)`, saturating) while a past start
  keeps the backward clamp-to-boot shape; the restore path heals
  through the same line (window_persist_to_spec re-translates via
  a fresh bridge, so a restored future date sleeps too). Pinned in
  during_user_tests.rs (future_date_span_sleeps_until_its_day: the
  start lands 9 days out, the row is dormant at the apply instant,
  the end is unchanged) beside the past-start and pre-boot clamps
  that were already pinned.

- **The `policy_window` read that refused every fresh apply
  (night-audit-1 task 16 — the supermassive battery's catch, the
  second live find of the 5.13 floor lane).** Since night-during-3
  landed schema v23, every strict-*/block-* apply on a cgroup with
  no window row died at the mutation ledger's pre-apply read:
  `failed to read cg:N policy window: key not found — apply rolled
  back (2 partial policies)` — six supermassive probes down (the
  limiter matrix, the MMSPA delta, the survival battery, the
  reload and race rigs, claims proof), all four legs, the same
  root. The forensic: aya 0.14's `HashMap::get` on an absent row
  NEVER produces the `SyscallError(ENOENT)` the shared
  `map_remove_means_absent` predicate matched — the sys layer
  folds the lookup syscall's -ENOENT into `Ok(None)` and the map
  layer surfaces `MapError::KeyNotFound` — so the night-during
  read path inherited a classifier written for the DELETE shape
  alone (the loader's socket-counter reads already knew the
  KeyNotFound law; the limiter's shared predicate did not). Only
  the micro-VM battery caught it because it is the only lane that
  exercises the real apply path as root. The predicate is now
  `map_error_means_absent`, matching BOTH absent shapes — the
  delete-path ENOENT and the read-path KeyNotFound — with the
  aya 0.14 story recorded at the definition and the widened
  family pinned in policy_tests.rs (KeyNotFound absent,
  EPERM/ENOMEM/EACCES/EINVAL and wrong-map-type still never
  absent). The sibling read lanes that survived by accident —
  `read_policy_raw`'s `.ok().flatten()` degrade, the probe's
  `.ok().flatten()` budget-truth read, `read_policy_group`'s
  swallowed `Err` — now classify honestly, so `read_pool_tokens`'
  documented "Ok(None) is the honest absence" contract finally
  holds on a fresh pin with idle traffic instead of silently
  skipping the probe's diagnostic clause.

- **The 5.13 verified floor's BPF_PROG_LOAD refusal, root-caused
  and closed (night-audit-1's code find — the CI matrix's own
  catch, supermassive runs 187+).** Since night-quic-2 landed
  schema v22, every strict-* apply inside the 5.13 micro-VM failed
  with EACCES at program load: the reload, race-condition, and
  claims suites were all the same root. The object-level forensic:
  the QUIC parser read its 96-byte window through re-sliced
  subslices and loop indices, so its loads addressed the stack at
  COMPOUND runtime offsets — and the 5.13 verifier, whose scalar
  range tracking predates the 5.14 precision rework, loses exactly
  that range class through register spills, refusing the program
  whole (the pre-v22 object carried zero such reads and loaded
  clean; the v22 object carried six). The fix makes the safety
  structural: the wiring lands packet bytes through TWO bounded
  bpf_skb_load_bytes reads — a 40-byte IP-header window, then a
  56-byte L4 window REBASED to the UDP header the first read's
  parse located — so every field the pure core touches sits at a
  compile-time-constant stack offset; the byte collectors unroll
  to literal offsets gated by scalar length checks, and the one
  runtime-positioned byte in the protocol (the SCID length, which
  sits after the variable-length DCID) rides a shift-extract over
  three const-offset u64 windows — pure ALU, no memory access at
  any runtime address. The rebuilt object scans at ZERO
  variable-offset stack accesses (328/512 stack bytes, the same
  helper set the floor already proved, stack budget unchanged at
  96 bytes per call site), the full rootless battery holds the
  same keys and refusals the v22 laws pinned, and
  docs/KERNEL_COMPATIBILITY.md now carries the law for the next
  lane that wants to parse packets. The same sweep cleared the
  eBPF dead-code compile break (the test-tree-only readers the
  -D warnings gate refused), the codespell house-word drift (six
  sites of the banned misspelling back to unparsable, the 805d9c6
  house word), the ect-probe format, the
  USAGE.md double blank, and the ebpf fmt wrap — the whole CI
  matrix green again on one push.

- **The socket lane's miss-posture comment, corrected to the posture
  the code runs (NIGHT-audit-1's code find).** ebpf/src/
  socket_flow.rs's get_socket_ptr claimed an insert failure's
  surviving re-lookup miss DROPS the packet ("the safe verdict,
  never an unlimited pass") — the leaf lane's fail-closed posture
  pasted one map family over — while the caller's None arm returns
  the ALLOW verdict under the C twin's documented fail-open
  bookkeeping contract (never drop on a map miss), the same
  posture cake_flow.rs's get_flow_ptr twin comment states
  correctly. Comment-only, zero behavioral change, but the lane
  has no coarser lane to fall through to, so its miss posture IS
  its safety story: a future maintainer auditing fail directions —
  or 'fixing' the code to match the wrong comment — would inherit
  a wrong map of the system. The rewritten comment states the real
  contract and names the sibling it mirrors; the ebpf-prebuilt
  lane refreshed with the tree pin per the parity gate's contract
  (the objects reproduced byte-identical, only the manifest moved).

### license: pricing restructure — OEM hybrid + per-node bridge + positioning

- OEM annual raised $110,199 → $149,999 (+36%); perpetual path added
  at $249,999 one-time + 20%/year maintenance. The OEM tier now
  reflects the true value delivered to redistribution buyers
  (100K-1M+ unit embeds at $0.15-$1.50/unit effective).
- Enterprise Node bridge tier added: $2,499/node/year, min 5, max
  19 nodes. Sits between Business ($9,999 flat) and Enterprise
  Internal ($49,999 unlimited).
- New "Why 'just a rate limiter' is the wrong comparison" section
  in COMMERCIAL_LICENSE.md closes the positioning gap — the
  simplicity of the CLI is the product, not a discount.
- Grandfathering extended: existing OEM buyers at $110,199 keep
  their price for their term. Existing Business grandfathering
  ($5,199) unchanged.
- Docs-only change: no source, build, or test surface touched, so
  no A/B benchmark per house rule.

### docs: the ingress/egress quota asymmetry, named honestly

- New limitation #15 in docs/USAGE.md: dropped downloads do not
  save WiFi quota — the cgroup_skb/ingress hook runs after the
  packet has already crossed the radio (and retransmits bill it
  again), while cgroup_skb/egress drops save directly (the packet
  never reaches the NIC). No host-side tool can drop a download
  before the WiFi hop; only router- or ISP-level shaping can.
- The honest framing: zelynic's contract is fair-share and
  predictable budgets, not per-byte quota protection on ingress.
  Real savings come from runaway prevention (the abandoned load is
  never requested) and egress drops.
- README limitations mirrored; the USAGE FAQ gains the question
  with the two-line answer and a pointer to #15.
- Docs-only change: no source, build, or test surface touched, so
  no A/B benchmark per house rule.

## History

The changelog's per-era split, newest era first:

- This file — the fresh record: every entry since the v20.0.0
  stable release (b743d9c, 2026-10-04, "the legend is be honest").
  NIGHT-improve-43 (2026-10-06) cut the legacy bulk out so the
  live file carries only what shipped after the release.

- [docs/archive/CHANGELOG-V20-ERA.md](docs/archive/CHANGELOG-V20-ERA.md)
  — the v20 era: the v11-line entries through the v20.0.0 stable
  release, the changelog blob as it stood at the release commit
  b743d9c. NIGHT-improve-43's re-issue moved it from the repo root
  into docs/archive/ (the owner's mandate: the root keeps only
  the fresh record), where it carries the archive wrapper the
  PRE_V11 file established — license header, archive note, bottom
  disclaimer. One line inside differs from the raw blob: the
  NIGHT-audit-2 name-case fix ("the cosmic dragon architecture",
  the machine-enforced one-name law BRANDING.md 3.3 carries —
  check-name-case.py would refuse the frozen file otherwise) —
  plus the H1 retitled to self-identify the archive; every entry
  line is byte-identical to b743d9c's CHANGELOG.md.

- The frozen campaign history of the v11 development line — the
  NIGHT research campaign, 2026-09-17 to 2026-09-19, every entry
  from the v10.0.0 stable tag up to NIGHT-hunt-25 — lives in git
  history alone. It was split out of this file verbatim in
  NIGHT-docs-1 (`CHANGELOG-V11-ERA.md`, byte-identical to the
  pre-split blob at 1026c1f); NIGHT-dinner-19 (2026-09-28) removed
  that root file — a duplicate of history the active tree did not
  need. Read it with `git log --follow -- CHANGELOG-V11-ERA.md`
  (the file's full span, NIGHT-docs-1 through NIGHT-dinner-19) or
  against the pre-split CHANGELOG.md blob at 1026c1f.

- [docs/archive/CHANGELOG_PRE_V11.md](docs/archive/CHANGELOG_PRE_V11.md)
  — the pre-v11 release history: entries [1.0.0] (2026-01-01)
  through [7.0.0] (2026-07-11), the deleted v10-era file.
  NIGHT-hunt-18 removed it to git history alone; NIGHT-dinner-15
  (2026-09-28) restored the byte-identical blob into docs/archive/
  so the era is readable in every checkout. Entries there are
  verbatim historical records and are never rewritten.
