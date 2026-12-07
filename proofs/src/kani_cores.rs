// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-frontier-Z6 (D1, the proven datapath): the bounded-model-
//! checking instrument. Each #[kani::proof] harness turns a named
//! law into a machine-checked theorem over FOR ALL INPUTS within
//! the harness's stated domain — the for-all tier above the
//! property sampler's thousands-of-cases tier. The kernel's own
//! doc claims this module proves: the fill-detect overflow guard
//! ("the exact branch only runs while elapsed < fill_ns, and the
//! product is bounded by construction"), the clamp family's
//! totality over hostile pre-states, the ladder bounds, and the
//! memo/cache decision table. The domain assumptions (the burst
//! representability contract, the hostile-state reachability) are
//! stated in the harness, never hidden.

use crate::drr_core as drr;
use crate::during_core as during;
use crate::hist_core as hist;
use crate::math_core::{self, Bucket, MAX_ENFORCABLE_BURST, NS_PER_SEC, Policy};
use crate::mmspa_core as mmspa;
use crate::quic_core as quic;
use crate::rate_ring_core as rate_ring;

/// The system's policy-rate ceiling: src/ebpf/limiter/types.rs's
/// MAX_RATE (1e12 bytes per second), the value the parse family's
/// u128 exact math refuses to exceed (parse.rs's own ceiling check).
/// The enforcement theorems quantify over the REACHABLE policy
/// domain — no CLI path can write a rate above this ceiling, so the
/// for-all proofs carry the same bound the system itself enforces.
/// (Types.rs is not #[path]-includeable standalone — its crate
/// paths — so the constant is restated here beside its source; the
/// userspace parse pins hold the two in lockstep.)
const SYSTEM_MAX_RATE: u64 = 1_000_000_000_000;

fn pol(rate: u64, burst: u64) -> Policy {
    Policy {
        rate_bps: rate,
        burst_bytes: burst,
        floor_bps: 0,
        ceil_bps: 0,
        group_id: 0,
        flags: 0,
    }
}

/// THE refill totality theorem (night-frontier-Z12, the decomposed
/// shape; night-frontier-Z15, the magnitude law landed): for EVERY
/// (rate, burst, elapsed, frac) — rate UNBOUNDED, hostile
/// persistent-map state included, no SYSTEM_MAX_RATE assumption;
/// burst inside its representability contract — refill_credits
/// performs no overflowing arithmetic (kani's overflow checks are
/// the verdict), keeps the fraction law, keeps the zero-window
/// law, and keeps the credited whole's magnitude law (whole <=
/// rate + burst, saturating) — all three output laws for-all.
///
/// The decompositions that fit the pinned solver generation (the Z12
/// census holds the measurements): (1) the fill-detect moved to the
/// PRODUCT side of the threshold (math_atomics.rs's split-multiply
/// guard — the doc contract's own predicate, "the exact arithmetic
/// only runs while elapsed x rate < 2 x burst x NS_PER_SEC", now
/// stated literally, bit-exact for every input), so the overflow
/// guard is structural — two cap-bounded multiplies and a
/// shift-carry compare with the overflow case routed to the fill
/// branch — and the theorem needs no derivation through a symbolic
/// division (the inversion class the pre-Z12 shape died behind: the
/// division-derived guard asked the solver to reason from elapsed <
/// (2 x burst x NS) / rate to elapsed x rate < 2 x burst x NS, a
/// variable-multiplier relation the measured census grinds past
/// every ceiling). (2) The credited whole's magnitude law
/// (whole <= rate + burst) RODE the sampled tier from Z6 to Z14
/// by the Z12 census's probe record — the multiply-monotonicity
/// derivation class (elapsed capped at one second implies
/// elapsed x rate <= NS x rate) measured undecided — and the Z15
/// re-census measured the DIRECT obligation on the post-Z12 bytes
/// deciding in 2.1 s solo, 2.5 s inside this standing harness (the
/// Z12-era probes measured a neighboring derivation class, not the
/// obligation itself; the split-multiply restructure had already
/// removed the circuit the probes ground on). The Z12 lesson
/// sharpened itself: a residue verdict is re-censused against the
/// CURRENT bytes before it is believed, because a code change
/// underneath a census can retire the wall without a sound. The
/// sampled tier still hammers the law (4096 cases per run, the
/// defense-in-depth shape) and the rootless boundary vectors hold
/// the edges.
#[kani::proof]
fn refill_credits_is_total_and_domain_bounded_for_all_inputs() {
    let rate: u64 = kani::any();
    let burst: u64 = kani::any();
    kani::assume(burst <= MAX_ENFORCABLE_BURST);
    let elapsed: u64 = kani::any();
    let frac: u64 = kani::any();
    let (whole, new_frac) = math_core::refill_credits(rate, burst, elapsed, frac);
    assert!(new_frac < NS_PER_SEC, "fraction escaped its domain");
    assert!(
        whole <= rate.saturating_add(burst),
        "the credited whole exceeded rate + burst"
    );
    if rate == 0 || elapsed == 0 {
        let healthy = if frac < NS_PER_SEC { frac } else { 0 };
        assert_eq!((whole, new_frac), (0, healthy), "zero-window credit");
    }
}

/// THE clamp-family theorem: for EVERY hostile pre-state the
/// persistent maps can carry (tokens/frac/stamp arbitrary, burst
/// inside its representability contract, now forward, backward, or
/// absurd) the full enforce path performs no overflowing arithmetic,
/// answers a boolean verdict, leaves the stock at or under burst
/// (the seed clamp and the post-add cap, single-threaded), and keeps
/// the sanitized fraction in its domain. Decidable under the Z12
/// shape: the path's only variable multiplier is refill_credits'
/// CHECKED product (the fill branch absorbs the overflow case), so
/// every remaining obligation is a range claim or a CAS
/// composition — the classes the Z12 census measured decidable.
#[kani::proof]
fn enforce_is_total_and_clamped_for_all_hostile_states() {
    let rate: u64 = kani::any();
    let burst: u64 = kani::any();
    kani::assume(burst <= MAX_ENFORCABLE_BURST);
    let tokens: u64 = kani::any();
    let frac: u64 = kani::any();
    let last: u64 = kani::any();
    let now: u64 = kani::any();
    let pkt: u32 = kani::any();
    let policy = pol(rate, burst);
    let mut b = Bucket {
        tokens,
        last_refill_ns: last,
        frac_rem: frac,
    };
    let verdict = math_core::enforce(&policy, &mut b, pkt, now, None);
    assert!(verdict == 0 || verdict == 1, "verdict escaped boolean");
    assert!(b.tokens <= burst, "stock escaped the burst cap");
    // The v6 sanitize law is ON READ: an owned window stores a
    // healthy fraction; an unowned one leaves the stored word
    // untouched (hostile stored values are re-sanitized at every
    // read, never trusted).
    if now > last && rate > 0 {
        assert!(
            b.frac_rem < NS_PER_SEC,
            "an owned window stored an unhealthy fraction"
        );
    } else {
        assert_eq!(
            b.frac_rem, frac,
            "an unowned window moved the stored fraction"
        );
    }
}

/// THE sufficiency theorem: one consume attempt against any state
/// deducts exactly the packet iff the stock covered it — the
/// never-over-allow / never-resurrect pair, for all inputs.
#[kani::proof]
fn consume_sufficiency_is_decisive_for_all_inputs() {
    let tokens: u64 = kani::any();
    let pkt: u32 = kani::any();
    let mut b = Bucket {
        tokens,
        last_refill_ns: 0,
        frac_rem: 0,
    };
    let allowed = math_core::try_consume(&mut b, pkt);
    let want = u64::from(pkt);
    assert_eq!(allowed, tokens >= want, "sufficiency verdict wrong");
    if allowed {
        assert_eq!(b.tokens, tokens - want, "consume deducted the wrong amount");
    } else {
        assert_eq!(b.tokens, tokens, "a dropped packet moved the stock");
    }
}

/// THE ladder theorem: for EVERY u64 both log2 ladders answer inside
/// [0, 31] — the bounds the AND-mask verifier proof rides — and the
/// ladder boundaries land exactly on the powers of two.
#[kani::proof]
fn bucket_ladders_are_bounded_and_exact_for_all_inputs() {
    let a: u64 = kani::any();
    assert!(hist::size_bucket(a) <= 31, "size ladder escaped");
    assert!(hist::srtt_bucket(a) <= 31, "srtt ladder escaped");
    let k: u64 = kani::any();
    kani::assume(k >= 1 && k <= 31);
    let power = 1u64 << k;
    assert_eq!(hist::size_bucket(power) as u64, k, "power-of-two boundary");
    assert_eq!(
        hist::size_bucket(power - 1) as u64,
        k - 1,
        "pre-boundary value"
    );
    assert_eq!(hist::srtt_bucket(power) as u64, k, "srtt power boundary");
}

/// THE day-domain theorem: any u64 wall instant reduces into
/// [0, NS_PER_DAY), and the window verdict is total for any row
/// bytes (unknown kinds enforce, spans compare their own pair).
#[kani::proof]
fn window_domain_is_total_for_all_inputs() {
    let wall: u64 = kani::any();
    assert!(
        during::wall_of_day_ns(wall) < during::NS_PER_DAY,
        "day domain escaped"
    );
    let kind: u32 = kani::any();
    let start_mono: u64 = kani::any();
    let end_mono: u64 = kani::any();
    let start_s: u32 = kani::any();
    let end_s: u32 = kani::any();
    let now: u64 = kani::any();
    let offset: u64 = kani::any();
    let win = during::PolicyWindow {
        kind,
        reserved: 0,
        start_mono_ns: start_mono,
        end_mono_ns: end_mono,
        start_s,
        end_s,
    };
    let active = during::window_active(&win, now, offset);
    if kind != during::WINDOW_KIND_SPAN && kind != during::WINDOW_KIND_DAILY {
        assert!(active, "an unknown kind must enforce");
    }
    if kind == during::WINDOW_KIND_SPAN {
        assert_eq!(
            active,
            now >= start_mono && now < end_mono,
            "span verdict left its law"
        );
    }
}

/// THE margin theorem (night-frontier-Z12, the decomposed shape):
/// the fire-early margin erodes BOTH edges toward less enforcement,
/// so a wider margin can only shrink the active set, never grow it —
/// for every (rel, len, margin) triple in the u64 domain, quantified
/// over the extracted comparator (during.rs's daily_active_rel, the
/// function the datapath's daily gate calls after the day
/// reduction).
///
/// The decomposition the census bought: the pre-Z12 harness ran the
/// implication through TWO daily_active calls, each recomputing the
/// two constant-modulo day reductions — a relation across four mod
/// circuits the measured census ground past every ceiling. The Z12
/// shape quantifies over the extracted comparator (a pure
/// three-comparison law, decided) and leaves the day-reduction
/// composition to the sampled tier and the during_tests vector
/// family: the proptest hammers daily_active's end-to-end margin
/// law per run, the vectors pin the midnight-wrap edges, and the
/// window-domain theorem (standing) pins the reduction's totality.
#[kani::proof]
fn margin_erodes_both_edges_for_all_comparator_states() {
    let rel: u64 = kani::any();
    let len: u64 = kani::any();
    let margin: u64 = kani::any();
    let wider = margin.saturating_add(1);
    if during::daily_active_rel(rel, len, wider) {
        assert!(
            during::daily_active_rel(rel, len, margin),
            "a wider margin grew the active set"
        );
    }
}

/// THE memo theorem: the packed memo word round-trips both halves
/// losslessly for EVERY (generation, root) pair, and the cache
/// decision table answers exactly the documented verdict for every
/// (memo, generation, aliveness) shape.
#[kani::proof]
fn memo_and_cache_table_hold_for_all_inputs() {
    let generation: u32 = kani::any();
    let root: u32 = kani::any();
    let word = mmspa::memo_value(generation, root);
    assert_eq!(mmspa::memo_gen(word), generation, "generation half");
    assert_eq!(mmspa::memo_root(word), root, "root half");

    let memo: u64 = kani::any();
    let cur: u32 = kani::any();
    let alive: bool = kani::any();
    assert!(
        matches!(
            mmspa::cache_verdict(None, cur, alive),
            mmspa::CacheVerdict::Walk
        ),
        "an absent memo must walk"
    );
    let verdict = mmspa::cache_verdict(Some(memo), cur, alive);
    if mmspa::memo_gen(memo) != cur {
        assert!(
            matches!(verdict, mmspa::CacheVerdict::Walk),
            "stale memo must walk"
        );
    } else {
        match mmspa::memo_root(memo) {
            0 => assert!(
                matches!(verdict, mmspa::CacheVerdict::Allow),
                "zero root must allow"
            ),
            r => match verdict {
                mmspa::CacheVerdict::Enforce(e) => {
                    assert_eq!(e, r, "enforce named a different root");
                    assert!(alive, "enforced a dead root's policy");
                }
                mmspa::CacheVerdict::Walk => assert!(!alive, "a live root must enforce"),
                mmspa::CacheVerdict::Allow => panic!("nonzero root allowed"),
            },
        }
    }
}

/// THE ring index theorem (night-frontier-Z12, lemma one of the
/// ring pair): for EVERY clock reading the slot index stays inside
/// the array — (now / 1s) % 8 < 8 — the bound the slice indexing
/// rides. A single constant-division site with a range verdict, the
/// class the census decides in fractions of a second; the
/// pre-Z12 shape ground because the protocol harness related the
/// function's internally derived index to the harness's own
/// recomputation across the call boundary, a circuit-equivalence
/// class the census measured undecided.
#[kani::proof]
fn ring_index_is_bounded_for_all_clocks() {
    let now: u64 = kani::any();
    let w = now / rate_ring::RING_WINDOW_NS;
    let idx = (w % rate_ring::RING_SLOTS) as usize;
    assert!(idx < rate_ring::RING_SLOTS as usize, "the modulo bound");
}

/// THE ring protocol theorem (night-frontier-Z12, lemma two of the
/// ring pair): over the residue-complete clock range [0, 8 s) every
/// slot's stamp moves lawfully — forward only, and the target slot's
/// stamp lands exactly on the window index whenever its pre-state
/// was at or behind the clock (the boundary CAS cannot lose
/// uncontended); a future stamp is left untouched; no slot ever
/// moves backward.
///
/// The domain is the lemma decomposition the census bought, stated
/// honestly: [0, 8 s) covers w = now / 1s in [0, 8), so the slot
/// index w % 8 equals w and every index residue 0..8 occurs. Every
/// BEHAVIOR class the law quantifies over has a representative in
/// this range: the pre-state stamps are arbitrary u64 (all three
/// comparison classes against w occur), all eight target slots are
/// reachable, len is arbitrary. The unbounded generalization is the
/// protocol's translation invariance under w -> w + 8k — the index
/// map depends on w only through w % 8 and the law's comparisons
/// only through the ordered classes — and the unbounded index
/// ARITHMETIC is lemma one above. The pre-Z12 harness claimed the
/// unbounded range in one shot and ground past every ceiling; this
/// pair proves the same laws as the two lemmas the solver can
/// actually decide.
#[kani::proof]
fn ring_book_stamps_lawfully_over_clock_range() {
    let mut ring = rate_ring::RateRing::default();
    let stamps: [u64; 8] = kani::any();
    let bytes0: [u64; 8] = kani::any();
    for i in 0..8 {
        ring.slots[i] = rate_ring::RateSlot {
            window: stamps[i],
            bytes: bytes0[i],
        };
    }
    let now: u64 = kani::any();
    kani::assume(now < 8 * rate_ring::RING_WINDOW_NS);
    let len: u32 = kani::any();
    let before = ring;
    rate_ring::ring_book(&mut ring, now, len);
    let w = now / rate_ring::RING_WINDOW_NS;
    for i in 0..8 {
        assert!(
            ring.slots[i].window >= before.slots[i].window,
            "a stamp moved backward"
        );
        if (i as u64) == w % rate_ring::RING_SLOTS && before.slots[i].window <= w {
            assert_eq!(
                ring.slots[i].window, w,
                "a behind-or-current stamp must land on w"
            );
        } else {
            assert_eq!(
                ring.slots[i].window, before.slots[i].window,
                "a non-target or future slot moved"
            );
        }
    }
}

/// THE share-state theorem: the note step keeps the packed word's
/// laws for every input — the epoch truncation, the running
/// increment discipline, and the peak ratchet that never sits below
/// the running count. The epoch laws ride the MASKED compare since
/// night-arc-gems-1: the stored field is the counter masked to 28
/// bits and the note step compares the counter masked the same way,
/// so "rollover" means stored != now_epoch & 0x0FFF_FFFF — the raw
/// counter beyond 2^28 epochs no longer reads as a rollover (the
/// ~310-day fairness regression the fix closed).
#[kani::proof]
fn share_note_keeps_its_word_laws_for_all_inputs() {
    let word: u64 = kani::any();
    let now_epoch: u32 = kani::any();
    let drew: bool = kani::any();
    let now_masked = now_epoch & 0x0FFF_FFFF;
    let stored = drr::pool_share_epoch(word);
    let old_running = drr::pool_share_running(word);
    let after = drr::pool_share_note(word, now_epoch, drew);
    let running_out = drr::pool_share_running(after);
    assert!(
        drr::pool_share_peak(after) >= running_out,
        "peak below running"
    );
    if stored != now_masked {
        assert_eq!(
            drr::pool_share_epoch(after),
            now_masked,
            "rollover epoch law (masked contract)"
        );
        assert_eq!(
            drr::pool_share_last(after),
            old_running,
            "retired running into last"
        );
    }
    if !drew && stored == now_masked {
        let expected = old_running.saturating_add(1).min(0xFFF);
        assert_eq!(
            running_out, expected,
            "the running count only moves on a fresh ask"
        );
    }
}

/// THE hint theorem: the learn step confirms exactly a repeated
/// nonzero sighting, restarts on a change, and never confirms zero —
/// for every (old, new) length in the RFC 9000 v1 range.
#[kani::proof]
fn hint_learn_holds_its_state_machine_for_all_sightings() {
    let old_len: u8 = kani::any();
    kani::assume(old_len <= quic::QUIC_MAX_CID_LEN);
    let len: u8 = kani::any();
    kani::assume(len <= quic::QUIC_MAX_CID_LEN);
    let old = quic::hint_word(old_len);
    let after = quic::hint_learn(old, len);
    if len == old_len && len != 0 {
        assert!(
            quic::hint_confirmed(after),
            "a repeat sighting must confirm"
        );
    } else {
        assert!(
            !quic::hint_confirmed(after),
            "a changed or zero sighting must not confirm"
        );
        assert_eq!(quic::hint_len(after), len, "the learned length must land");
    }
}

/// THE bounded-key theorem: the flow key is total over any window
/// shape in its real domain — a 16-byte L4 window, any offset, any
/// CID length at or under the RFC 9000 v1 bound — the 5.13 floor
/// law's bounded collector, for all (bytes, offset, length). The
/// determinism half (the same window mixes twice to the same key)
/// rides the property sampler: the for-all encoding's duplicated
/// splitmix64 circuits do not decide on this solver generation, and
/// a pure fn called twice on identical inputs is structurally one
/// circuit — the sampled tier carries it honestly.
#[kani::proof]
fn flow_key_bounded_is_total_for_all_window_shapes() {
    let buf: [u8; 16] = kani::any();
    let off: usize = kani::any();
    kani::assume(off < 32);
    let len: usize = kani::any();
    kani::assume(len <= quic::QUIC_MAX_CID_LEN as usize);
    let cookie: u64 = kani::any();
    let _key = quic::flow_key_bounded(cookie, &buf, off, len);
}
