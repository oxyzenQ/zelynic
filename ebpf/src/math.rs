// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial
//
// The zelynic enforcement math, extracted pure (NIGHT-depthbore-1):
// the token-bucket arithmetic that runs inside the BPF program, with
// zero aya/eBPF dependencies so the SAME file compiles into the
// kernel object (ebpf/src/bin/limiter.rs wires it with #[path]) AND
// into the userspace test tree (src/ebpf/limiter/mod.rs wires it the
// same way), where test/ebpf/limiter/math_tests.rs pins it
// rootlessly. The functions are verbatim moves from the limiter
// program; the depthbore-1 frac sanitization (v6), the boost-38 SMP
// rewrite (v7), the lts-8 consume retry (v8), and the master-3
// atomic block booking (v9) are marked in place.
//
// This module must stay `core`-only: no std, no alloc, no aya — any
// dependency added here reaches both trees at once. core::sync::
// atomic and core::ptr are core; the SMP rewrite keeps that contract.
//
// ---------------------------------------------------------------------------
// NIGHT-lts-8 (schema v8, no layout change): the CAS consume gained a
// bounded straight-line RETRY (try_consume below) — under a many-CPU
// burst on one bucket the single attempt falsely dropped affordable
// packets 1.35% of the time; four attempts cut that 28x with the
// never-over-allow invariant untouched. SMP pins: the budget-covers
// pair in test/ebpf/limiter/math_smp_tests.rs.
// ---------------------------------------------------------------------------
// NIGHT-boost-38: SMP-safe enforcement (schema v7, no layout change).
//
// The v6 and earlier `enforce` mutated the bucket through the plain
// struct reference: load tokens, add refill, subtract the packet,
// store. bpf_map_lookup_elem hands every CPU the SAME map value
// address with no lock, so two CPUs inside the same hook on the same
// bucket (a cgroup with traffic on several CPUs — six parallel curls
// on a 64-core runner is the E2E case) could interleave freely:
//
//   CPU A: load tokens=0        CPU B: load tokens=0        (same
//   CPU A: refill +1MB          stale pre-state)             race
//   CPU A: store tokens=1MB     CPU B: refill +1MB           window
//   CPU A: allow 64KB -> 0xF400 CPU B: store tokens=1MB      (A's
//                              consume clobbered by B's store — the
//                              deducted tokens resurrect)
//
// Two failure shapes, both measured on the E2E runners before this
// fix: resurrected consume (130-146% of budget under 2-6 concurrent
// flows — the strict-multi and curl-burst reds of 2026-09-24) and
// double-credit (two CPUs crediting one refill window from the same
// stale last_refill_ns). Single-flow rows never showed it — the race
// needs concurrency; the "TCP/GSO lottery" attribution in the
// supermassive comments was this bug wearing a costume (client ratio
// swinging 97.6%..161.2% across runs — pure scheduling lottery).
//
// The v7 rewrite is lock-free and layout-preserving (the same u64
// fields at the same offsets; pinned v6 maps stay structurally
// valid — the schema bump forces the one-time reload so no v6
// program keeps enforcing with the racy object):
//
//  * Window ownership: the refill is credited by exactly one CPU —
//    the one whose compare_exchange on last_refill_ns wins the
//    window [last, now]. Losers skip crediting (their window is a
//    subset of the winner's; the tail they lose is bounded by one
//    inter-packet gap and errs toward dropping, never over-allow).
//    A window is credited at most once; double-credit is impossible.
//  * Atomic consume: the packet deduction is a compare_exchange
//    from a value that provably covers the packet, so tokens can
//    neither wrap (no transient underflow for a concurrent clamp to
//    misread) nor resurrect (a lost deduction is re-attempted
//    against the fresh value, and losing it drops — never allows).
//  * Atomic stats: every counter moves by fetch_add; lost increments
//    (the ledger undercounting allowed bytes mid-contention) are
//    gone.
//
// Single-threaded behavior is bit-identical to v6 (the math_tests
// pins that predate this rewrite pass unchanged; the SMP invariants
// live in test/ebpf/limiter/math_smp_tests.rs). One documented,
// bounded divergence: under contention the refill winner's frac_rem
// store is not ordered against the NEXT winner's load, so a sub-byte
// fraction may be lost per contended window pair — at most one byte
// of credit per collision, in the safe direction, invisible next to
// the 1.02 GSO epsilon.
//
// Kernel requirement: 64-bit BPF_ATOMIC RMW (fetch_add) and
// BPF_CMPXCHG landed in Linux 5.12; the verified floor (5.13,
// docs/KERNEL_COMPATIBILITY.md) is above it, so the ISA gate moves
// nothing. The code compiles to straight-line CAS sequences — no
// loops, no spin locks, no verifier surprises.
// ---------------------------------------------------------------------------

use core::sync::atomic::{AtomicU64, Ordering};

// ---------------------------------------------------------------------------
// Access primitives for the persistent bucket fields (NIGHT-boost-38).
//
// The BPF ISA has RMW atomics (BPF_ATOMIC fetch-add / cmpxchg, 5.12+)
// but NO atomic load/store — aligned 64-bit LD/ST are single
// instructions and naturally atomic (the kernel's READ_ONCE/
// WRITE_ONCE pattern: volatile). Rust's AtomicU64::load compiles to
// an LLVM `load atomic` node the BPF backend cannot select
// ("Cannot select: AtomicLoad", verified against bpf-linker 0.11.1
// and the pinned nightly LLVM) — so loads/stores ride the volatile
// helpers and only genuine RMW (fetch_add, compare_exchange) rides
// core's AtomicU64, which lowers to the BPF_ATOMIC ISA.
// ---------------------------------------------------------------------------

/// READ_ONCE for one bucket field (see the block comment above).
#[inline(always)]
fn read_once(p: *const u64) -> u64 {
    // SAFETY: the caller hands a pointer to a live, 8-aligned u64
    // field of a map value (or a test-tree struct).
    unsafe { p.read_volatile() }
}

/// WRITE_ONCE for one bucket field (see the block comment above).
#[inline(always)]
fn write_once(p: *mut u64, v: u64) {
    // SAFETY: same contract as read_once, mut variant.
    unsafe { p.write_volatile(v) }
}

/// The atomic RMW view of one u64 field: fetch_add /
/// compare_exchange only — loads and stores go through read_once /
/// write_once (the block comment above explains why). The returned
/// reference borrows the pointed-to field for the caller's scope,
/// exactly like `AtomicU64::from_ptr` below it.
#[inline(always)]
fn rmw_view<'a>(p: *mut u64) -> &'a AtomicU64 {
    // SAFETY: same 8-aligned-field contract as read_once.
    unsafe { AtomicU64::from_ptr(p) }
}

// ---------------------------------------------------------------------------
// Shared layout contract (kept identical to the userspace mirrors:
// PolicyRaw, BucketRaw, LimiterStatsRaw in src/ebpf/limiter/types.rs).
// The compile-time size pins guarantee the layouts can never drift
// silently; the userspace tests assert the third copy.
// ---------------------------------------------------------------------------

/// The BPF-side policy layout; the userspace mirror is `PolicyRaw`
/// in src/ebpf/limiter/types.rs (layout contract). group_id == 0 means
/// "individual" (use cgroup bucket); group_id != 0 means "shared
/// group" (use the group bucket keyed by group_id).
///
/// `flags` (charger-core-3b, schema v15) occupies the four bytes of
/// padding the v2 layout always carried at offset 20 — the struct
/// stays exactly 24 bytes, so the size pin below is unchanged, but a
/// field that used to be unspecified padding is now CONTRACT: bit 0
/// is `POLICY_FLAG_PER_SOCKET`. Every userspace write sets it
/// explicitly (never trusts inherited padding), and the schema bump
/// wipes pinned maps once (the one-time re-apply contract), so no
/// pre-v15 entry can leak a garbage bit into the new lane.
///
/// `floor_bps`/`ceil_bps` (NIGHT-improve-40, schema v24): the DRR
/// pool's GUARANTEE BRACKET — the per-LEAF minimum and maximum the
/// fair-share machinery clamps its epoch allowance between (the
/// HTB rate/ceil idiom carried into a policer that cannot queue).
/// The zero sentinel is UNSET on both sides: a row carrying 0/0 is
/// the exact v23 arithmetic, pinned as the fail-open posture (a
/// cold row, an un-upgraded persistence file, a miss — never a
/// surprise bracket). The layout grows 24 -> 40 bytes with the two
/// u64s inserted BETWEEN burst_bytes and the tail word pair, so
/// group_id/flags move 20 -> 32/36 and the offset pins carry the
/// move; the bump wipes the pinned policy maps once (the same
/// one-time re-apply contract as v15), so no pre-v24 entry can be
/// READ as a 40-byte row it was never written as.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Policy {
    pub rate_bps: u64,
    pub burst_bytes: u64,
    /// The guarantee bracket's floor (schema v24): the per-leaf
    /// guaranteed MINIMUM rate — the epoch allowance never earns
    /// below it while the pool can cover the split. 0 = unset.
    pub floor_bps: u64,
    /// The guarantee bracket's ceiling (schema v24): the per-leaf
    /// MAXIMUM rate — the epoch allowance never earns above it,
    /// and it binds even a lone drawer. 0 = unset.
    pub ceil_bps: u64,
    pub group_id: u32,
    pub flags: u32,
}

/// Policy flag bit 0 (charger-core-3b): enforce per SOCKET, not per
/// cgroup — the lane for one process with many sockets (a server:
/// every connection gets its own bucket at the policy rate; the
/// cgroup total is bounded by rate x concurrent sockets, not by
/// rate). Rides the individual lane only; a policy carrying both a
/// group_id and this bit is never written by userspace, and the
/// datapath honors the flag first (the explicit newer intent).
// allow(dead_code): the userspace test tree compiles this file
// without the datapath that reads the bit (its mirror lives in
// types.rs, pinned there); the BPF object's try_enforce is the
// reader — the rate_ring.rs module-level twin of this rationale.
#[allow(dead_code)]
pub const POLICY_FLAG_PER_SOCKET: u32 = 1 << 0;

/// The BPF-side token-bucket layout, schema v2 (userspace mirror:
/// `BucketRaw` in src/ebpf/limiter/types.rs — the layout contract).
///
/// `frac_rem` tracks the sub-byte fractional remainder from the
/// refill calculation: `(elapsed_ns * rate_bps) % NS_PER_SEC`.
/// Without this, integer division truncates up to ~1 byte per
/// refill, causing 0.5-1% rate error at common rates.
///
/// NIGHT-boost-38: the fields stay plain `u64` (the pinned layout is
/// the contract); `enforce` takes its atomic views of them through
/// `AtomicU64::from_ptr` at the access site, so no schema migration
/// of the persistent maps is needed for the SMP fix.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bucket {
    pub tokens: u64,
    pub last_refill_ns: u64,
    pub frac_rem: u64,
}

/// The BPF-side stats layout (userspace mirror: `LimiterStatsRaw`
/// in src/ebpf/limiter/types.rs — the layout contract). Combined
/// download + upload enforcement stats per cgroup.
///
/// v26 (night-spark-4, the CE ledger): the two tail words book the
/// ECN-first lane's own truth — packets DELIVERED CE-marked, written
/// by book_rescue's correction (math_atomics.rs) at the exact spot
/// the drop booking moves to the allowed column. Pure append: the
/// four legacy counters keep their offsets, every pre-v26 reader of
/// the head reads unchanged.
///
/// v28 (night-spark-7, the quota telemetry's math — Layer 4 of the
/// quota saver): the tail grows again, 48 -> 64 bytes, the same
/// pure-append law. `bytes_saved_by_edt` (offset 48) was booked on
/// the egress policed path as the lane's theoretical budget minus
/// the volume actually delivered — rate x elapsed minus uploaded.
/// night-quota-audit (2026-11-09, schema v29) RETIRED that booking:
/// the formula's only nonzero content is the budget an idle sender
/// never used (a saturated paced lane books nothing; an idle-ish
/// lane books rate x capped-gap per packet — the owner's live
/// reading had it erring HIGH by up to 36.8x against the doc's
/// "errs LOW, never high" contract), and a pacer reschedules bytes
/// rather than removing them. The word stays at its offset reading
/// zero — the pure-append law keeps every pre-v29 reader unchanged
/// — and the quota saved total is the lane whose physics actually
/// withhold bytes: ECN's one-for-one marks (the RECWN userspace
/// estimate joined the EDT word in retirement, night-recvn-audit,
/// schema v30 — the window-law counterfactual booked a clamp that
/// rarely binds, 10-30x HIGH on the owner's live reading).
/// `bytes_saved_by_ecn` (offset 56) is booked by book_rescue's
/// correction beside the ce_marked pair it already writes: every
/// delivered CE-marked byte is a byte that never becomes a
/// loss-and-retransmission pair, booked one-for-one (the estimate's
/// conservative floor). The saved total carries no other live
/// booking; the derivation histories live in docs/COSMIC_DRAGON_ARC.md
/// and the schema contract history. Every pre-v28 reader of the head
/// and the v26 tail reads unchanged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimiterStats {
    pub packets_allowed: u64,
    pub packets_dropped: u64,
    pub bytes_allowed: u64,
    pub bytes_dropped: u64,
    pub ce_marked_packets: u64,
    pub ce_marked_bytes: u64,
    /// The egress pacing lane's retired saved word, bytes (v28):
    /// booked (rate x elapsed) - uploaded until night-quota-audit
    /// (schema v29) retired the counterfactual — the formula's only
    /// nonzero content was the budget an idle sender never used.
    /// Kept at offset 48 for layout stability; reads zero from v29
    /// on.
    pub bytes_saved_by_edt: u64,
    /// The ECN lane's saved volume, bytes (v28): one-for-one with
    /// ce_marked_bytes — every delivered mark is a byte that never
    /// becomes a retransmission.
    pub bytes_saved_by_ecn: u64,
    /// The measured-srtt ratchet, microseconds (night-verify-final,
    /// schema v33): the high-water of the DOWNLOAD sockets' own
    /// measured srtt this row's policy has seen — written by the
    /// ingress prime site from the recwn hint row's harvest word
    /// (the RTT callback's samples), read by the status surfaces as
    /// recwn_limits.measured_srtt_us and folded into the
    /// binding-window derivation the v31 law computes kernel-side
    /// (window = rate x max(measured srtt, 200 ms)). Zero =
    /// unmeasured: the row births at zero (the get_stats
    /// initializer), the reclaim paths delete it beside the
    /// counters. The check-then-store ratchet never lowers — a
    /// stale high-water only overstates the pipe a live socket
    /// derives, the honest direction for an observability word.
    pub measured_srtt_us: u64,
}

// The block wrap keeps each assert! invocation in statement position:
// the macro's expansion in expression position trips the
// semicolon-in-expression future-incompat lint under the kani
// toolchain (rust-lang/rust#79813, a coming hard error). Identical
// layout contracts, zero generated-code change.
const _: () = {
    assert!(core::mem::size_of::<Policy>() == 40);
};
const _: () = {
    assert!(core::mem::size_of::<Bucket>() == 24);
};
const _: () = {
    assert!(core::mem::size_of::<LimiterStats>() == 72);
};

/// Refill rate math: nanoseconds per second.
pub const NS_PER_SEC: u64 = 1_000_000_000;

/// Hard ceiling a stored `burst_bytes` may carry INTO the refill
/// math (NIGHT-improve-10 / security-3). The maps are persistent
/// kernel state that outlives any writer: pins survive process exit,
/// and the pin path is writable by any root process. The userspace
/// `default_burst` clamp (100 MB) is a contract, not a guarantee the
/// kernel side may trust — the enforcement boundary sanitizes for
/// itself. The value is the exact mathematical ceiling under which
/// every product `enforce` can form is provably representable in
/// u64: `2 * burst * NS_PER_SEC` (the fill-detect threshold) and
/// `tokens + 2 * burst` (the worst pre-cap sum) both stay in range.
/// A stored burst above the bound is corruption or drift; it is
/// clamped, never honored. Mirrored in userspace as
/// `MAX_ENFORCABLE_BURST` in src/ebpf/limiter/types.rs (layout
/// contract sibling — both sides pin the value in tests).
pub const MAX_ENFORCABLE_BURST: u64 = u64::MAX / (2 * NS_PER_SEC);

/// Hard ceiling a stored `rate_bps` may carry INTO the enforcement
/// math (security-3's rate half, gems-1): the userspace write ladder
/// caps rate at 1 TB/s (`MAX_RATE`, src/ebpf/limiter/types.rs) —
/// mirrored here, both sides pin the value in tests.
pub const MAX_ENFORCABLE_RATE: u64 = 1_000_000_000_000;

/// The security-3 sanitization, one row at a time: clamp a hostile
/// or drifted policy row to the enforcement bounds before any
/// consumer sees it (gems-1 — the burst clamp extracted from
/// try_enforce so the rate clamp lands beside it, each field clamped
/// to its OWN bound: the old single-trigger shape rebuilt the row
/// with a full-size burst even when only the rate drifted). Healthy
/// rows pass through byte-identical. Not `.min()`: `Ord::min` is not
/// const-stable on the pinned toolchain (the E0658 find).
pub const fn sane_policy(pol: &Policy) -> Policy {
    Policy {
        rate_bps: if pol.rate_bps > MAX_ENFORCABLE_RATE {
            MAX_ENFORCABLE_RATE
        } else {
            pol.rate_bps
        },
        burst_bytes: if pol.burst_bytes > MAX_ENFORCABLE_BURST {
            MAX_ENFORCABLE_BURST
        } else {
            pol.burst_bytes
        },
        floor_bps: pol.floor_bps,
        ceil_bps: pol.ceil_bps,
        group_id: pol.group_id,
        flags: pol.flags,
    }
}

/// Refill the bucket's window and enforce the clamp family — the
/// extracted half of `enforce` (NIGHT-upgrade-charger-core-1c lifted
/// it out so the DRR datapath can refill the SHARED POOL with the
/// exact arithmetic the legacy path uses; `enforce` now composes it
/// with the consume, bit-identical to the pre-split flow).
///
/// Everything here is the SMP orchestration the boost-38 rewrite
/// owns: the security-3 seed clamp, the window-ownership CAS
/// (exactly one CPU credits [last, now]; losers skip — their window
/// is a subset of the winner's), the token credit with the burst
/// cap, and the absurd-excursion heal for a hostile future stamp.
#[inline(always)]
pub fn refill_window(pol: &Policy, bkt: &mut Bucket, now: u64) {
    // Field pointers, taken once (the layout pins above guarantee
    // the 8-aligned repr(C) offsets: tokens 0, last_refill_ns 8,
    // frac_rem 16 — and every BPF hash map value the kernel hands
    // out is 8-aligned, so the views are valid for the struct's
    // lifetime). Loads/stores ride read_once/write_once; RMW rides
    // rmw_view (see the access-primitive block above).
    let tokens_ptr = core::ptr::addr_of_mut!(bkt.tokens);
    let last_refill_ptr = core::ptr::addr_of_mut!(bkt.last_refill_ns);
    let frac_rem_ptr = core::ptr::addr_of_mut!(bkt.frac_rem);

    // security-3 trust boundary, v7 one-shot form: clamp a stored
    // token count above the current burst to burst before any
    // consumer sees it. Single-threaded this is the old in-place
    // rewrite (a static hostile value never has a contender); under
    // SMP contention a lost CAS retries on the next packet — the
    // clamp converges across packets instead of looping here (no
    // loop body for the verifier to bound, and an unclamped
    // transient never outlives the contended window).
    let seeded = read_once(tokens_ptr);
    if seeded > pol.burst_bytes {
        let _ = rmw_view(tokens_ptr).compare_exchange(
            seeded,
            pol.burst_bytes,
            Ordering::Relaxed,
            Ordering::Relaxed,
        );
    }

    // Refill window ownership (NIGHT-boost-38): exactly one CPU
    // credits [last, now]. Single-threaded this is bit-identical to
    // the v6 flow — the unconditional last_refill_ns = now store
    // becomes a CAS that cannot fail, the refill is the same
    // refill_credits arithmetic, the cap is the same burst cap.
    // Under contention the loser skips crediting: its window is a
    // subset of the winner's, so the aggregate credit equals the
    // union of the owned windows — each nanosecond is paid once,
    // never twice.
    let last = read_once(last_refill_ptr);
    let mut elapsed = now.saturating_sub(last);
    // Cap elapsed at 1 second to limit burst after idle.
    if elapsed > NS_PER_SEC {
        elapsed = NS_PER_SEC;
    }
    // The v6 code stored last_refill_ns = now unconditionally. The
    // v7 window rule keeps the forward case identical and closes the
    // stall fountain the unconditional store left open under SMP
    // (found by the math_smp_tests clock-skew hammer: allowed bytes
    // at 80x the true credit):
    //  * now > last — the forward case: the ownership CAS. The
    //    winner credits [last, now]; the loser skips (its window is
    //    a subset of the winner's — each nanosecond paid once).
    //  * now < last with a small excursion (<= 1 s) — a stale
    //    sampler: this CPU sampled ktime, stalled, and other CPUs
    //    already advanced the stamp past it. The interval behind the
    //    stamp is already owned and paid upstream; moving the stamp
    //    back would re-credit it (the fountain). SKIP — no store, no
    //    credit. The credit stays exactly conserved.
    //  * now < last with an absurd excursion (> 1 s) — hostile or
    //    drifted bucket state (a BPF program cannot stall a second
    //    between two instructions): heal the stamp forward-CAS-style
    //    with no credit, the v6 sanitization family's answer to a
    //    corrupted future last_refill_ns.
    if now > last {
        let owns_window = rmw_view(last_refill_ptr)
            .compare_exchange(last, now, Ordering::AcqRel, Ordering::Acquire)
            .is_ok();
        if owns_window && elapsed > 0 && pol.rate_bps > 0 {
            let (whole, new_frac) = refill_credits(
                pol.rate_bps,
                pol.burst_bytes,
                elapsed,
                read_once(frac_rem_ptr),
            );
            // Credit the owned window, then enforce the v6 cap
            // shape: tokens + refill above burst collapse to burst
            // and the fraction resets. The post-add clamp is
            // one-shot CAS like the seed clamp — a contended miss
            // retries on the next packet and the transient
            // overshoot is bounded by one refill quantum.
            let before_add = rmw_view(tokens_ptr).fetch_add(whole, Ordering::AcqRel);
            if before_add.saturating_add(whole) > pol.burst_bytes {
                let over = read_once(tokens_ptr);
                if over > pol.burst_bytes {
                    let _ = rmw_view(tokens_ptr).compare_exchange(
                        over,
                        pol.burst_bytes,
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    );
                }
                write_once(frac_rem_ptr, 0);
            } else {
                // The release edge of the ownership CAS precedes
                // this store, not the other way around — a next
                // winner may read a stale fraction (module docs:
                // bounded, sub-byte, safe direction).
                write_once(frac_rem_ptr, new_frac);
            }
        }
    } else if last.saturating_sub(now) > NS_PER_SEC {
        // The absurd excursion: hostile or drifted state (see the
        // window-rule comment above) — heal the stamp, credit
        // nothing (elapsed saturated to zero, matching v6's hostile
        // guard).
        let _ = rmw_view(last_refill_ptr).compare_exchange(
            last,
            now,
            Ordering::Relaxed,
            Ordering::Relaxed,
        );
    }
}

/// Refill tokens and enforce. `pol` is the policy, `bkt` the bucket
/// (individual or group), `stats` an optional stats entry (None when
/// the stats insert failed — keep enforcing without bookkeeping).
/// The body is SMP-safe (the boost-38
/// module docs); the refill arithmetic lives in [`refill_credits`],
/// everything here is atomic orchestration: the security-3 seed
/// clamp, the window-ownership CAS, the token credit and cap, and
/// the lts-8 retry consume (`try_consume`). Fractional remainder
/// tracking keeps the rate precise; the refill multiply is
/// overflow-safe (the fill-detect shape, preserved verbatim in
/// refill_credits).
///
/// Schema v6 (NIGHT-depthbore-1): `frac_rem` is sanitized on read —
/// the third persistent stored field, the one the v4 clamp family
/// missed. A healthy remainder is always < NS_PER_SEC (the math
/// maintains that invariant itself), so a larger value is drift or
/// hostile writes; treating it as empty completes the clamp family
/// (burst, tokens, frac — each clamped to the healthy value the
/// math itself would have stored: invisible healthy, total hostile).
#[inline(always)]
pub fn enforce(
    pol: &Policy,
    bkt: &mut Bucket,
    pkt_len: u32,
    now: u64,
    stats: Option<&mut LimiterStats>,
) -> i32 {
    // The extracted refill (charger-core-1c): the window credit and
    // the clamp family, shared verbatim with the DRR pool path.
    refill_window(pol, bkt, now);

    // Atomic consume with the bounded contention retry (NIGHT-lts-8,
    // try_consume below): deduct only from a value that provably
    // covers the packet; a concurrent deduction between read and CAS
    // re-observes and retries. A fetch_sub-and-revert shape would
    // transiently wrap tokens negative (u64 underflow) and hand a
    // concurrent clamp a huge value to misread — the CAS never lets
    // tokens leave the valid range, and a fully lost consume drops
    // (the safe verdict) instead of allowing.
    let allowed = try_consume(bkt, pkt_len);
    match stats {
        Some(s) if allowed => {
            book(s, true, pkt_len);
            1
        }
        Some(s) => {
            book(s, false, pkt_len);
            0
        }
        None => {
            if allowed {
                1
            } else {
                0
            }
        }
    }
}

/// Atomic consume with the bounded contention retry (NIGHT-lts-8,
/// schema v8). One attempt is the boost-38 shape: read, verify
/// sufficiency, CAS. Under a many-CPU burst on one bucket (every core
/// hammering the same cgroup or shared group bucket at line rate —
/// the exact shape the owner's "extreme burst packets in
/// nanoseconds" ask names), a concurrent deduction between the read
/// and the CAS makes the attempt fail even though the fresh value
/// still covers the packet: the budget-covers probe (8 threads, 2048
/// one-byte packets, seed exactly covering demand) dropped 27.55
/// packets per run at one attempt — 1.35% of all packets, every one
/// of them affordable. Four attempts, each against its own fresh
/// read, took that to 0.975 (a 28x reduction; zero at 2-4 threads),
/// the residual still erring to the safe verdict. The
/// never-over-allow invariant is per-attempt — every deduction passes
/// through a sufficiency-verified CAS, so the retry recovers only
/// affordable packets. Uncontended, the first attempt is the whole
/// story (verdicts and state bit-identical to v7; the drop path gains
/// three volatile reads). Four is the probe-measured sweet spot —
/// 28x below the single-attempt false-drop rate at 8 threads, with
/// further attempts buying under a third of that again; it is a
/// documented behavior, not a tuning surface. Written out, not
/// looped — the boost-38
/// verifier posture holds; the SMP pins live in math_smp_tests.rs.
#[inline(always)]
pub fn try_consume(bkt: &mut Bucket, pkt_len: u32) -> bool {
    let tokens_ptr = core::ptr::addr_of_mut!(bkt.tokens);
    let want = u64::from(pkt_len);
    macro_rules! consume_attempt {
        () => {
            let observed = read_once(tokens_ptr);
            if observed >= want
                && rmw_view(tokens_ptr)
                    .compare_exchange(
                        observed,
                        observed - want,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    )
                    .is_ok()
            {
                return true;
            }
        };
    }
    consume_attempt!();
    consume_attempt!();
    consume_attempt!();
    consume_attempt!();
    false
}

// NIGHT-improve-44: the 600-line cap split — the atomic-operation
// family lives in math_atomics.rs now, #[path]-wired as a nested
// module with a glob re-export (math::tokens_read and its siblings
// resolve as they always did, in the bin root and the rootless test
// tree alike).
#[path = "math_atomics.rs"]
mod math_atomics;
pub use math_atomics::*;
