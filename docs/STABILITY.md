<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Stability, LTS, and the nightly eBPF toolchain

> **The one-paragraph answer.** zelynic's eBPF build toolchain — the
> `aya-ebpf` crate family compiled by a pinned nightly rustc and linked
> by bpf-linker — is experimental software by any honest measure. The
> product quarantines that experiment at BUILD time: the eBPF objects
> are cross-compiled, structurally validated, and embedded inside the
> one release binary. At RUN time a zelynic deployment needs only a
> Linux kernel, root, and the single file — no rustup, no nightly, no
> bpf-linker, no LLVM, no clang. Production stability therefore does
> not depend on the experimental half; it depends on the kernel
> interface, which is the most stable ABI Linux maintains. This page
> documents that layering, and then — because a stability page that
> only markets is a lie — the residual limits, exactly what they cost,
> and what to do when one of them bites.

## The layering contract

| Layer | What it needs | Stability source |
|---|---|---|
| **Runtime (every install)** | kernel 5.15.0+, cgroup v2 unified hierarchy, BPF filesystem, root. One self-contained binary. | The kernel's eBPF UAPI — stable ABI, verified matrix in [KERNEL_COMPATIBILITY.md](KERNEL_COMPATIBILITY.md) |
| **Release artifacts** | Nothing else. Each tarball is `zelynic` + `LICENSE` + `README.md`; the eBPF objects ride inside the binary (`include_bytes!`, aligned + structurally validated at build time). | Built by CI on ephemeral runners; consumer machines never see any toolchain |
| **Build from source** | rustup with the stable `1.98.1` pin (userspace), the dated `nightly-2026-09-18` pin (eBPF objects only, nested build in `build.rs`), bpf-linker `0.11.1` prebuilt. | All three installed by one command: `scripts/dev/bootstrap-ebpf.sh` |

The split is deliberate. The userspace binary — the CLI, output
rendering, rate parsing, every verb's plumbing — builds on the
pinned STABLE toolchain and would keep building on any future stable.
The nightly exists for exactly one reason: the `aya-ebpf` crates
require `#![feature()]` gates that stable rustc rejects, so the BPF
object side cannot leave nightly today. That is the experimental
dependency, and it is fenced into `build.rs`'s nested cross-build.

## Why the nightly is DATED, not floating

`ebpf/rust-toolchain.toml` pins `nightly-2026-09-18`, not `nightly`.
A floating nightly is a moving target: any upstream regression would
break every from-source build at once, and no two machines could
produce identical objects. The dated pin makes the eBPF build
reproducible and reviewable — the rustc that compiles the BPF objects
is a specific, inspectable artifact. The pin and bpf-linker `0.11.1`
are a validated pair (the selection rationale lives in
[PURE_RUST_EVALUATION.md](PURE_RUST_EVALUATION.md)); bumping either is
an owner-controlled, deliberate act, not something the ecosystem does
to the project overnight.

## The LTS isolation contract

A release binary already shipped does not depend on any toolchain
component continuing to exist:

- Rust could delete the nightly archive, bpf-linker could vanish from
  GitHub, aya could rewrite its API — **every already-downloaded
  zelynic binary keeps working**, because its BPF programs were
  compiled, embedded, and verified at build time. The binary's
  lifetime is bounded by the kernels it runs on, not by the Rust
  release train.
- The inverse coupling is equally fenced: build.rs strips host-CPU
  and host-linker rustflags from the nested eBPF build
  (NIGHT-hunt-28), so the embedded objects are identical no matter
  which profile or host compiled them. A native-tune build can never
  produce objects a plain build would not.
- Recovery state is versioned, not toolchain-bound: the pinned map
  carries a schema version, and `zelynic recover` repairs or clears
  state left by older binaries (see [USAGE.md](USAGE.md)).

This is the sense in which zelynic is production-stable while its eBPF
dependencies are not: **stability is a property of what ships, and
only reviewed, embedded, kernel-verified artifacts ship.**

## The output determinism contract (night-depth-hardening-1)

The same host state must render byte-identical output on every
supported distro (5.15+), run to run — text report and JSON document
alike. This is an LTS property: scripts diff frames, operators diff
sessions, and a row that swaps position between two polls (or between
a jammy 5.15 floor box and a current kernel) reads as a change that
never happened. The kernel makes no promises the display can borrow —
the /proc/net table's row order is hash-bucket enumeration, the
per-pid fd list is readdir order, and both reshuffle across boots,
rehashes, and distros. So every output row order is a TOTAL order the
kernel never perturbs:

- **The census rows** — sockets sort established-first, queued-first,
  the kernel inode the final tie (unique per socket, kernel-global);
  holders sort busiest-first, any-queued-first, pid the final tie
  (`sort_sockets_for_display` / `sort_holders_for_display`, applied
  once at census build, consumed everywhere).
- **The policy rows** — cgroup ID ascending; the status surfaces'
  name-first law (case-insensitive displayed name, then cgroup ID).
- **The ranked boards** — accumulated totals desc, ties by cgroup ID
  (the session board never reshuffles between frames on a tie); the
  baseline panel weights desc, ties by ID; the byte-rank surfaces
  bytes desc, ties riding the census's intrinsic order.
- **The maps** — every HashMap in a render path is a LOOKUP table
  (cookie, inode, label joins); no output iterates one. The JSON
  document's field order is declaration order, the hand-written
  writer's contract.
- **The alarm mouths** — the identity pins' STALE lines print uri
  ascending (`read_identity_pins_in` imposes the pin grammar's own
  unique display word as the list's total order, the readdir beneath
  it absorbed like every other walk order); the k8s resolver's
  ambiguity list rides the same uid-ascending law.

The compositional pins (`test/ebpf/render/determinism_tests.rs`)
prove the law end to end: a census built from permuted input
converges under the two laws, and the traffic focus, the text report,
and the JSON document are byte-identical across renders and across
input orders — the same guarantee the cross-distro matrix
([CROSS_DISTRO_RESULTS.md](CROSS_DISTRO_RESULTS.md)) verifies on
hardware. A future row source that iterates an unordered container
fails these pins before it ships.

The release-time proof of the pure layer's half of this contract is
the golden-vector corpus (night-frontier-Z5): eighteen frozen
`/proc/net` rows with byte-exact verdicts, walked by
`cargo test --locked golden_vectors` on every CI run and every
release tag, mirrored in
[GOLDEN_VECTORS.md](GOLDEN_VECTORS.md) — the attestation appendix
that ships with the release package. A verdict that drifts fails the
corpus before it can drift a frame; a release whose corpus changed
carries the verdict diff in its release notes.

## Honest limits (the 99% section)

None of the above makes the system perfect. These are the real
residual risks, ranked by how likely they are to matter:

1. **Kernel verifier drift.** The BPF verifier is tightened release
   over release; a program the 6.18 kernel accepts can, in principle,
   be rejected by a future kernel's stricter checks. Mitigation: the
   cross-distro matrix ([CROSS_DISTRO_RESULTS.md](CROSS_DISTRO_RESULTS.md))
   covers the kernels real users run, `zelynic doctor` preflights
   load capability before any policy work, and a load failure is a
   loud, branded error with its full cause chain — never a silent
   no-op. Residual cost: on an exotic kernel/config outside the
   matrix, zelynic may refuse to start. It will not misbehave.
2. **Dated-nightly aging.** The pin receives no fixes; if a future
   rustup or glibc change breaks the archived toolchain, from-source
   builds stall until the owner re-pins (a deliberate, tested bump).
   Release binaries are unaffected — this limit only bites people
   building new binaries from source, and it bites loudly: build.rs's
   preflight names the exact broken prerequisite with its one-command
   repair (`scripts/dev/bootstrap-ebpf.sh`, which also detects and
   reinstalls a DAMAGED pin).
3. **aya upstream evolution.** The `aya`/`aya-ebpf` APIs move fast;
   a re-pin (limit 2) may require code changes on the zelynic side.
   The dependency set is minimal and every direct dependency has a
   recorded call-site justification
   ([DEPENDENCY_AUDIT.md](DEPENDENCY_AUDIT.md)), so the surface that
   upstream churn can reach is deliberately small.
4. **Measurement physics, not toolchain.** Loopback GSO granularity
   bounds sub-skb rates, the min-RTO cushion shapes near-capacity
   aggregates, and a policer drops rather than queues — these are
   documented model limits of rate enforcement on Linux
   ([PERFORMANCE.md](PERFORMANCE.md)), not bugs, and no toolchain
   change can remove them. NIGHT-lts-8 split the granularity limit
   in two and closed half of it: the sub-skb BUCKET regime (a burst
   cap below the 64 KiB GSO/GRO super-packet could never admit that
   packet class) is gone — `default_burst`'s floor is now one full
   super-packet, so no rate is barred from its own packet class on a
   default kernel; the sub-skb WINDOW regime (a measurement window
   whose refill cannot bank a whole skb sees bimodal delivery on
   loopback) survives as physics, window-aware in the supermassive
   model. The residual: BIG TCP links (kernel 6.x, opt-in per-link
   `gro-max-size` above 64 KiB) keep the old bucket physics — an
   inherent property of any bounded bucket. Under extreme many-CPU
   bursts on one bucket, the consume path's four-attempt retry
   (schema v8) cuts contention-lost false drops of affordable
   packets by 28x; the residue still errs to the safe verdict
   (drop, never over-allow).
5. **Long-uptime monitor endurance (bounded by design, audited
   2026-09; the scale widened NIGHT-lts-5).** An eagle-eyes session
   that runs for months accumulates per-cgroup totals in u128
   (widened from u64 in NIGHT-lts-5, the server long-endurance
   ask): the session ledger's honest ceiling is now ~340 million
   QUETTABYTES (~8.7e21 years of 1-Tbps traffic — past the SI
   prefix list's end), saturating and never wrapping, never
   panicking (every arithmetic surface in the session path stays
   saturating since the NIGHT-boost-16 audit). The kernel maps'
   own lifetime counters keep the C twin's plain adds (u64, wrap
   horizon 18.4 EB — ~4.7 years of 1-Tbps traffic through one
   cgroup, a real long-endurance server horizon since lts-5 took
   the ask seriously): the userspace deltas are WRAP-COHERENT with
   them (modulo-2^64 subtraction, the loader's lts-5 fix — the old
   saturating clamp zeroed every post-wrap poll and froze the
   wrapped cgroup's rates and totals for another full 18.4 EB), so
   the wrap itself is invisible on the board: the deltas stay
   true, the session ledger keeps counting, and the map counter's
   own lifetime figure (the per-socket [dl | ul] legs) renders its
   modulo value through the u64 ladder. The leaderboard's entry
   count mirrors the kernel's own 4096-slot counter-map ceiling
   (`MAX_TRACKED_CGROUPS`, raised 1024 → 4096 in NIGHT-improve-31
   for dense hosts), so cgroup churn cannot grow the monitor's
   memory. The counter maps themselves are recreated at every
   `eagle-eyes` start — the session horizon resets on restart.
   Full detail: [SAFETY_ANALYSIS.md](SAFETY_ANALYSIS.md), the
   accumulate-explosion audit; the scale contract:
   [USAGE.md](USAGE.md), the zettabyte paragraph.
6. **The mass-departure release window (audited NIGHT-hunt-Z6,
   2026-10-02).** A fair-shared policy whose leaf count collapses
   (24 leaves hot, 18 leaving at once) runs its survivors UNDER
   policy for the window it takes the drawee peak — the
   allowance's divisor, a decaying high-water — to fall to the
   living count: one share released every eight 100 ms epochs, so
   a 24 -> 6 departure recovers across ~14.4 s (measured: 19.7%
   of policy over the first 4 s, a perfectly even split across
   the survivors; 53.1% over the 20 s span as the shares climb
   back). The tradeoff is deliberate — the peak cannot tell a
   departed leaf from a starved one, and dropping it fast would
   re-open the silence monopoly it was built to cover — and it
   fails in the safe direction: an under-admit, never an
   over-admit, bounded and self-healing. Pinned from both sides
   in the high-load battery (test/ebpf/limiter/
   drr_highload_tests.rs); the full table:
   [SAFETY_ANALYSIS.md](SAFETY_ANALYSIS.md), the NIGHT-hunt-Z6
   section.

The honest summary the owner stands behind: **99% production-useful,
and the missing 1% fails closed and says so.**

## The silent-killer inventory (NIGHT-ultimate-2, 2026-09-24)

The owner's question: "is zelynic already for LTS long usage?
strong, killers but silent?" The audit walked every class of failure
that could END or DRAIN a months-long deployment quietly, and the
inventory below is the answer — one killer found and fixed, every
other class already fenced:

- **Memory growth — fenced.** Every long-lived structure is bounded
  by construction: the session leaderboard mirrors the kernel's own
  4096-slot map ceiling (`MAX_TRACKED_CGROUPS`, the NIGHT-improve-31
  dense-host raise), the two cookie maps
  are LRU (self-evicting, session-scoped), both `/proc` caches are
  rebuilt in place behind their TTLs (identity 10s, connections 3s),
  the diff engine's shadow and buffers scale with terminal size, and
  the per-frame join map is replaced, never appended.
- **FD leaks — fenced.** The pidfd join opens one pidfd per PID,
  marks failure sticky, and closes explicitly per scan (the Copy
  redesign makes re-entrant drop recursion structurally impossible —
  the boost-26 incident and its regression pin); the pidfd_getfd
  local copies close on every path including the failure path.
- **Arithmetic endurance — fenced.** Every userspace accumulator
  saturates (boost-16), and since NIGHT-lts-5 the session ledger is
  u128 (ceiling ~340 million QB) while the kernel counters' u64
  wrap is COHERENT end to end (the loader's modulo deltas keep a
  wrapped counter's rates and totals true — the saturating clamp
  it replaced froze the cgroup silent); the limiter clamps every
  stored value it consumes (security-3/depthbore-1).
- **Kernel resource leaks — fenced.** Observer maps are
  session-scoped and freed at detach; the limiter's pinned state is
  reclaimed by `unstrict`/`u --all`/`recover` with bucket-slot
  return (improve-10), and since NIGHT-lts-7 the return covers the
  SHARED group buckets too (a group's slots go back when its last
  reference does — unstrict from lts-7, recover closing the gap at
  NIGHT-dinner-6; see the found-and-fixed row below); a reboot
  clears bpffs by design (the documented no-residue contract).
- **Time — fenced.** Uptime rides `Instant` (CLOCK_MONOTONIC: no
  wall-clock jumps, no NTP step, no wrap inside any realistic
  session horizon); every rate divides by the configured interval,
  never by measured wall time; and since NIGHT-lts-7 the loop's
  first-render epoch floors instead of panicking when the monitor
  starts within one refresh of the monotonic epoch (the boot-edge
  `Instant::now() - refresh` underflow a systemd-started monitor
  died on — the boot edge now waits one refresh instead).
- **The group-bucket leak — FOUND AND FIXED (NIGHT-lts-7).** The
  second genuine silent killer, and the exact shape of this
  audit's ask: every group-lane invocation banks a fresh
  quasi-random group id, the shared bucket maps hold 256 slots
  each, and NOTHING ever deleted a group entry (the improve-10
  reclaim deliberately skipped them — "no single removal may
  decide that lifecycle"). ~256 invocations on a long-lived host —
  days of scripted use, weeks of daily use — filled the maps
  irreversibly, and the next group's bucket lookup failed into the
  fail-open allow: every member silently enforced UNLIMITED, the
  one failure a bandwidth manager must never have. Fixed at both
  layers: userspace reclaims a group's shared slots when the LAST
  policy referencing it goes (captured read-before-write on every
  apply and unstrict, swept once after — the lifecycle decision
  moved to the last reference, where it belongs), and the kernel
  side degrades a failed group lookup to each member's own bucket
  at the group rate — over-admission against the shared intent,
  never unlimited. Pinned: the dead-group decision core and the
  capture contract (reclaim_tests.rs); the verbose trace names the
  256-entry budget.
- **The forever-monitor — FOUND AND FIXED (this audit).** The one
  genuine silent killer: Rust ignores SIGPIPE, and the diff engine
  discarded emission errors with no consequence, so a piped
  `zelynic eagle-eyes | head -3` left a root process running forever
  — eBPF attached, `/proc` walks on cadence, every write discarded —
  until reboot, invisible except in `ps`. The diff engine's own
  comment claimed "a short-reader kills the monitor quietly"; the
  code never implemented it. Now it does: a failed emission (EPIPE
  from a closed reader, ENOSPC from a filled sink) sets a sticky
  sink-death flag, the monitor loop checks it after every beat, and
  the session leaves quietly — alt screen restored, observer
  detached, exit 0. A slow-but-open reader can never trip it (a
  full pipe blocks, it does not error); std's `write_all` retries
  `Interrupted`, so only real deaths count. Five pins hold the
  mechanism (test/terminal/sink_death_tests.rs); the live re-proof
  is the owner-host battery's lane.
- **The garbled-terminal pipe entry — PREVENTED (NIGHT-boost-28).**
  The sink-death exit fenced the pipe monitor's RUN; the entry was
  still open and worse: `sudo zelynic ee | grep` keeps stdin on the
  real terminal while stdout is the pipe, so the enter path
  raw-moded the REAL terminal (echo off, ISIG off — Ctrl+C dead)
  while every alt-screen byte and frame painted into the pipe, and
  the loop spun forever holding root — a garbled terminal plus a
  hidden root process. eagle-eyes now refuses any non-interactive
  stdio BEFORE root work, terminal state, or BPF load: the gate
  (`terminal::require_interactive`) sits in the handler (teaching
  `status --print-json` for scripts) and again inside
  `AltScreen::enter` as the structural backstop; the stdin twin
  covers redirected input (`ee < /dev/null`) whose frames used to
  paint on the MAIN screen with keys that could never arrive; and
  `Monitor::open` returns `Result` so no enter failure can degrade
  into the old silent pipe session. Prevention at the door, the
  sink-death containment still armed behind it (a pty can die
  mid-run); unit pins (test/terminal/interactive_guard_tests.rs)
  and the piped-subprocess integration pin
  (test/integration/monitor_guard.rs) hold both layers.
- **The violent-death terminal wreck — MITIGATED (NIGHT-boost-33).**
  Every clean exit path restores the terminal (AltScreen's Drop),
  but `kill -9` and `pkill zelynic` run no user code: the process
  vanished, the terminal stayed raw (echo off, ISIG off, alt screen
  holding the frame) — for a root-held monitor the worst residual
  shape after boost-28: the machine fine, enforcement fine (the
  pinned maps survive by design), the USER blind. The monitor now
  arms a forked guard child BEFORE the alt screen takes the
  terminal: the child parks in one blocking `read(2)` on a pipe —
  zero CPU, zero wakeups, no polling — and the kernel's own fd
  teardown (the one thing no signal can skip) closes the parent's
  write end the instant the parent dies, any way it dies. EOF wakes
  the child: it restores the shell's termios, writes the exact
  ALT_EXIT bytes, exits. A clean exit sends a stand-down byte first
  (the parent's own restore is the authoritative one — the two can
  never race), and the open-failure path leaves the guard in
  restore mode. The child survives the killing itself: its name
  (`zny-tguard`) does not match `pkill zelynic`, and it leaves the
  process group (setsid) so a group kill cannot reach it either.
  It touches no BPF state, no pins — enforcement continuity is the
  architecture's contract, never the guard's. The pure pins
  (restore-bytes lockstep, the name shape) live in
  test/terminal/termguard_tests.rs; the fork/EOF mechanics are the
  CI kill-tui battery's lane (it SIGKILLs a real monitor on a real
  pty five times per run).

- **The block-drop ledger drift — FOUND AND FIXED (NIGHT-master-3).**
  The depth audit of the block and unstrict families (the owner's
  "peak hardened, strong, ready lts; avoid leaks even micro
  packets/data" ask) walked the rate-0 verdict path end to end and
  found the block family's one soft spot — not in enforcement (the
  drop itself was total since schema v3, the hard `return 0` before
  any bucket logic) but in its BOOKING: the v5 code that made blocked
  drops visible kept the plain `+=` on packets_dropped/bytes_dropped,
  the exact read-modify-write the v7 SMP rewrite erased everywhere
  else — so a blocked cgroup with traffic on several CPUs (the
  typical shape: a multi-threaded app someone blocked for eating
  the network) lost drop increments, and `zelynic rates`/status
  under-reported the enforcement that was in fact total. Schema v9
  routes the block verdict through the same atomic fetch_add
  (`math::book`) the enforce() path rides, with the SMP-exactness
  pin (math_tests.rs: 8 threads x 25k booked drops, ledger exact to
  the packet and byte). Two more audit closes ride the same commit:
  the group lane's group-id derivation moved from
  `pid*1000 + nanos%1000` (banded: same-pid ids lived inside one
  1000-wide window, colliding on pid-space wrap — two live groups
  then shared ONE bucket) to a splitmix64 mix over (pid, nanos)
  that spreads pairs across the full u32 space and never yields the
  0 individual-bucket sentinel; and the dead-group reclaim's
  verbose trace now counts THIS group's returned slots instead of
  the cumulative sum. Audited and accepted as-is, with rationale:
  the u32 cgroup-id keys (kernel and userspace truncate identically;
  kernfs ids are monotonic per boot and pins die at reboot, so a
  low-32 collision needs ~4 billion cgroup creations in one boot)
  and the watchdog fail-open (dormant — no writer exists; a future
  armer must re-run this audit against the block contract).

- **The init-path wholesale reset — FOUND AND FIXED
  (NIGHT-think-like-light-years-3, schema v11).** The extreme-burst
  endurance re-audit walked the birth instant of a fresh bucket
  under many-CPU fire and found the one plain wholesale write the
  v7/v8/v9 field-level story had left standing: `get_stats_ptr`
  and `get_bucket_ptr` (ebpf/src/bin/limiter.rs) inserted their
  init values with BPF_ANY — the C-era flag NIGHT-improve-29 swept
  out of the observer twin but never out of the limiter twin. A
  racing first-packet initializer could wholesale-reset an entry
  another CPU was already enforcing through: consumed tokens
  resurrected to the full burst (an over-allow of up to one
  burst), the window-ownership stamp rolled back to re-credit an
  already-paid window (bounded by the 1s elapsed cap), and booked
  stats increments vanished — no per-field atomic downstream can
  defend against the reset itself. The fix is the improve-29
  pattern verbatim: BPF_NOEXIST so the loser of the init race
  re-looks up and rides the winner's entry (one bucket, one
  birth, no resurrection); full-map inserts fail identically
  (E2BIG then the same fail-open relookup), so the slot budgets
  and the fail-open contract are unchanged. Landed through the
  sanctioned prebuilt-refresh cycle with the observer object
  reproduced byte-identically and parity green. The same audit
  closed the userspace twin's scale cost: the poll's ingress
  merge went from a linear find (O(egress x ingress) per poll,
  ~8.4M comparisons at the map ceiling) to a position-indexed
  O(n) merge with byte-identical output (loader.rs).

**Verdict: yes — LTS-ready for long usage.** Every silent-killer
class the audit could name is either bounded by construction,
self-healing, or (as of this audit) exits loudly-quietly on its own;
the residual risks are the five honest limits above, each documented
with its cost and its first command.

## The ultra-long-endurance audit (NIGHT-blade-6)

The blade-6 ask: depth-audit the ultra-long horizon — no memory
leaks, no overhead creep, no regressions, no fatal surprises across
the weeks a pinned enforcement or a days-long monitor session can
live. The audit walked every long-lived surface and asked one
question of each: what bounds this when nothing exits? The table is
the verdict — every collection is bounded or rebuilt, every raw
resource is closed or reaped, every counter saturates or wraps by
design, and the new endurance harness
(`sudo ./scripts/depth/endurance-test.sh`, below) turns the review
into a measured proof.

| Long-lived surface | The bound that holds it | The pin or proof |
|---|---|---|
| Per-socket byte maps (cookie-keyed, never-reused keys) | LRU, 4096 entries, session-scoped — cold sockets age out, a new socket always finds room | ebpf/src/main.rs map defs; the design note in docs/RESEARCH_TOOLCHAIN_AND_MONITORING.md |
| Per-cgroup observer counters | 4096-entry LRU hashes since the dinner-6 E1 rider, unpinned, freed at detach — an idle entry ages out and a live cgroup always finds room; a full map loses one packet's COUNT, never the packet | ebpf/src/main.rs (the allow-and-skip contract) |
| Policy/bucket/ring/stats maps (pinned, weeks) | 1024 slots each, 256 group slots — reclaim on unstrict/recover (the recover group sweep since NIGHT-dinner-6; the delivered-rate rings joined the family in NIGHT-hunt-Z4 — they were the one census-bounded map nothing handed back) keeps them proportional to LIVE policies | reclaim.rs (improve-10/lts-7/dinner-6/Z4); the endurance harness churns 300 cycles through the caps |
| The MMSPA leaf memo (pinned, weeks) | LRU, 4096 entries — dead leaves age out; every memo generation-stamped since NIGHT-perf-0 (schema v12): a mutation's O(1) counter bump retires the whole stale generation, the per-packet stamp check walks any insert that outlived the state it summarized (the insert race the whole-map sweep could not close), and a dead leaf never re-walks at all | ebpf/src/mmspa_resolve.rs + the verdict-table pins (perf-0); supermassive test_mmspa_subtree |
| The userspace session ledger (a days-long ee session) | MAX_TRACKED_CGROUPS — a userspace memory bound (a kernel HASH-ceiling mirror until the E1 rider's LRU swap); a fresh cgroup past the cap carries no row, the documented dense-session bound | session.rs (boost-16), pinned in the render tests |
| Identity/connection walks (TTL caches) | Rebuild-per-TTL — cache.clear() then a fresh /proc walk; dead cgroups cannot accumulate | identity/mod.rs, connections.rs refresh |
| The diff engine's buffers | Swap-based, clear-and-refill per frame — allocation-stable, zero per-frame cloning (NIGHT-blade-16 audited the whole pipeline against the cosmostrix reference and closed the last two per-frame allocations: the dirty flags and the run table now live in the screen, clear-and-refill like everything else) | terminal/diff.rs |
| Raw fds (pidfd, pidfd_getfd) | Explicit close() with the re-entrancy-safe state machine; the local fd closed after each cookie read | connections.rs PidFd |
| Child processes (terminal guard, rescue utils, update curl) | status()/output()/waitpid — no zombie can outlive its purpose | terminal/guard.rs, term_reset/mod.rs, update/mod.rs |
| The monitor loop itself | Quiet death on a dead sink — a piped reader leaving ends the session instead of spinning forever holding root | run_loop (ultimate-2) |
| Byte counters on the long horizon | u64 wraps at 18.4 EB per socket/cgroup (467+ years at line rate); packets at ~389,000 years; the limiter ledger is atomic (v7/v9) and the burst consume bounded-retry (v8), and since schema v11 the entry BIRTH itself is race-free (BPF_NOEXIST init — no token resurrection, no stamp rollback under a many-CPU first-packet burst) | math.rs + stats.rs pins; wrap_coherent_delta; limiter.rs init paths (think-like-light-years-3) |

Two audit notes worth their bytes. First, a suspected staleness bug
during the walk — "the identity map never refreshes inside the live
monitor, so a days-long ee session labels new apps raw cg:ids
forever" — turned out to be false: `poll_and_summarize` refreshes
the identity map on its own TTL at the end of every successful poll
(loader.rs), so labels stay fresh within 10s of any frame. Second,
the load-bearing subtlety for the harness: a slot leak of even ONE
entry per apply/unstrict cycle is fatal on a long-lived host (the
1024-entry maps fill, new applies fail), which is exactly why the
harness's 300-cycle churn is a proof and not a smoke — any leak
exhausts a cap mid-run and the next apply fails loudly, the maps'
own fail-loud contract turned into the oracle.

**The harness** (`scripts/depth/endurance-test.py`, the .sh wrapper
is the family pattern): churn-amplified LTS-budget proof (300
apply/unstrict cycles, half of them group-lane GROUP rounds
against the 256-slot group map, each round a full BPF
load/pin/unpin/unload cycle), a pty monitor soak (a live `ee` TUI
sampled at 1 Hz for resident memory, open fds, and thread count
against a documented budget), zero-residue verification (no pins, no
lock, no test cgroups), and the dmesg sweep. Full run ~100s, --quick
~40s — a wall-clock soak cannot prove endurance in CI time; churn
amplification can.

## The NIGHT-long-horizon-1 depth re-audit (2026-09-27)

The ask: a fresh adversarial walk of the five critical-infrastructure
surfaces — stability/crash, code hygiene, optimization, security
hardening, LTS stability — reporting honestly whether anything has
moved off peak, and mitigating only what is not already at peak. The
method was staged by priority (the directories that carry the weight
first — ebpf, commands, terminal — then the rest), targeted pattern
hunting across the full Rust tree (125 files, ~35K LOC), and raw-byte
verification of anything suspicious before it was flagged. The
verdict: every surface held its peak from the prior hunt/improve/
boost/ultimate passes — the table records the evidence, and the two
audit notes below it record what the walk actually taught.

| Surface | Verdict | The evidence the walk verified |
|---|---|---|
| Stability & crash | Peak — nothing to mitigate | Zero runtime `unwrap`/`expect`/`panic!` outside test modules (every hit sat inside a `#[cfg(test)]` block); the `fork()` in the sudo rescue is the disciplined shape — CString built before the fork, child restricted to async-signal-safe syscalls, `_exit(2)` so the parent's atexit machinery never runs in the orphan; `flock(2)` releases itself when the process dies (crash-safe by syscall semantics); the pinned-state reuse check refuses partial-failure states instead of reusing them |
| Code hygiene | Peak — no dragons left | No stale file references anywhere in README/docs/src/scripts; both `#[allow(dead_code)]` sites are documented contract anchors (`SCHEMA_VERSION` — the userspace/kernel parity pin, `BucketRaw` — the layout drift pin), not zombies; the "duplicate" function names resolve to deliberate read/render layering (limiter/stats.rs reads the maps, display.rs renders them) or cfg-gated dual definitions (capabilities' ebpf feature stub) |
| Optimization | Peak — micro-tuning would be over-engineering | The render loop reuses its line buffer (`clear()`, never reallocated) and emits through the diff engine; the per-socket byte join is POINT lookups over the known socket set (hundreds of syscalls) where map iteration would cost thousands per frame; the 50 ms wake costs one winsize ioctl and otherwise sleeps; result maps pre-allocate with capacity |
| Security hardening | Peak | Both external-process spawns are fixed-name, fixed-argument `Command` invocations (no shell, no user-controlled argv); the root rescue pins PATH to the system quartet (NIGHT-lts-1); `check-update` refuses euid 0 BEFORE any network I/O (NIGHT-hunt-11); rate parsing is strict with u128 exact math (no overflow shaping); /proc walks degrade gracefully on TOCTOU races (`.ok()?` skips the vanished process); lock.rs documents its symlink attack posture explicitly |
| LTS stability | Peak | Partial-failure states are enumerated and handled (bpffs full, memlimit hit, SIGKILL mid-attach — the pins-operational predicate); the 1024/256 map caps carry the unstrict/recover reclaim path so dead state cannot accumulate; the nightly is DATED not floating; the dependency tree is small, audited (docs/DEPENDENCY_AUDIT.md), and regressions are banned in CI (deny.toml) |

Two audit notes worth their bytes. First, the walk's only red flag —
an apparent `#ap]` token corrupting the eBPF limiter's map
declarations — dissolved under raw-byte verification (`od`): the file
actually carries `#[map]`, the aya-ebpf attribute, and the artifact
was a rendering quirk in the audit tooling itself. The lesson is the
one the supermassive engines already encode: verify at the byte level
before flagging, because a false critical is its own class of noise.
Second, every discipline the walk probed — the hunt-22
no-fabricated-absence contract, the ultimate-2 quiet death, the
boost-14 resize reactivity, the hunt-26 sticky geometry — was found
exactly where its CHANGELOG entry said it would be, doing exactly
what its docs claim. A repo whose code matches its paper trail under
adversarial re-reading is the definition of an audited peak: nothing
to mitigate, and the honest entry for the log is the record that the
walk happened and found the floor solid.

## When something breaks

| Symptom | First command | Why |
|---|---|---|
| A strict/limit command errors at BPF load | `zelynic doctor` | Preflights kernel eBPF support, cgroup v2, and BPF fs; names the missing piece |
| Limits behave oddly after a crash / old binary | `zelynic recover` | Repairs or clears pinned state via the schema version |
| Machine-wide sweep misbehaving | `sudo zelynic u --all` | Full unpin: every limit, link, and map removed in one shot |
| A from-source build dies on toolchain errors | `./scripts/dev/bootstrap-ebpf.sh` | Installs/repairs the dated nightly + bpf-linker pair, then builds |
| Uninstalling while limits are live | `./scripts/package/uninstall.sh` | Clears kernel enforcement BEFORE removing the binary (NIGHT-improve-15) |

Every runtime error prints its full cause chain (`caused by:` lines
naming map, syscall, and errno), and every failure mode above is
covered by the supermassive test suites — v1 (the limiter-scope
matrix: every policy shape locally and against the real internet,
NIGHT-refactor-2) and v2 (the survival battery: the 97-case CLI
depth stresstest of NIGHT-ultimate-3, the CLI guards, the SIGKILL
batteries, the post-kill regression re-proof, and the crash-family
teardown) — so the command surface is verified end-to-end on real
kernels, not asserted.

The from-source install script, for the record:
`scripts/package/install-on-my-machine.sh` detects the CPU's
x86-64-v3/v4 level, builds the release-tier musl binary the release
matrix parity-gates against, and installs it to `/usr/bin` — the one
install path, by law, no options (night-dragon-maintenance-7, the
zejtron mature-infra shape). A stale `~/.local/bin/zelynic` is
removed first so nothing shadows `/usr/bin`, the `-V` verdict is
verified at the destination, and the script is the install twin of
`scripts/package/uninstall.sh` (the table's uninstall row).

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
