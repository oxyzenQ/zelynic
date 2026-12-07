// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! eBPF loader — load, attach, and read cgroup counters directly.
//!
//! Simplified: no ring buffer. BPF program updates a hash map,
//! userspace reads the map directly every interval.
//!
//! NIGHT-improve-1 phase 3: the object is EMBEDDED — the pure-Rust
//! aya-ebpf build (build.rs nested nightly build) stages the
//! zelynic-observer ELF into OUT_DIR and it rides inside the binary
//! via include_bytes!. The former on-disk object search (bpf/ path,
//! /usr/lib/zelynic/) is gone: one binary, zero loose artifacts, and
//! the "BPF object file not found" error class is structurally
//! impossible now.

use anyhow::{Context, Result, bail};
use aya::{
    Ebpf,
    maps::{HashMap as BpfHashMap, MapError},
    programs::{CgroupAttachMode, CgroupSkb, CgroupSkbAttachType},
};
use std::fs::File;

use crate::ebpf::bpf_syscall::kernel_release;
use crate::ebpf::identity::IdentityMap;
use crate::ebpf::trace;
// Rendering of CounterSummary moved to src/ebpf/render.rs (NIGHT-hunt-7);
// the loader is now I/O-only. Byte formatting lives in
// limiter::format (unified decimal-SI, NIGHT-hunt-5).

/// The embedded pure-Rust observer object (NIGHT-improve-1 phase 3):
/// the aya-ebpf ELF staged into OUT_DIR by build.rs's nested nightly
/// build. `Ebpf::load` takes the bytes directly — no file path, no
/// object discovery, no "not found" error class.
///
/// NIGHT-hunt-30: wrapped in [`AlignedElf`] for guaranteed 8-byte
/// address alignment — the `object` crate's ELF64 parser requires
/// it, and the plain align-1 static landed unaligned on the owner
/// host (see src/ebpf/embedded.rs for the hunt record).
/// `pub(crate)` since night-depth-hardening-Z2: the sig ladder's
/// object-integrity depth hashes these exact bytes at runtime.
pub(crate) static OBSERVER_ELF: &[u8] = &crate::ebpf::embedded::AlignedElf::new(*include_bytes!(
    concat!(env!("OUT_DIR"), "/zelynic-observer.o")
))
.bytes;

/// Per-cgroup stats from BPF map (must match the observer
/// program's CgroupStats in ebpf/src/main.rs — layout contract).
/// Must be Plain Old Data for aya's Pod trait. The pre-boost-34
/// shape carried a third leg, `last_event_packet` — the event
/// throttle's bookmark, retired with the events ringbuf (the
/// kernel-6.8 cgroup_skb helper wall; see ebpf/src/main.rs header).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
#[repr(align(8))]
pub struct CgroupStatsRaw {
    pub packets: u64,
    pub bytes: u64,
}

/// SAFETY: CgroupStatsRaw is a plain `repr(align(8))` two-u64
/// aggregate (Copy, no references, zeroed-instance-safe) — the
/// value contract aya::Pod requires for a BPF map value; the
/// layout mirror pins the shape (types.rs layout contract).
unsafe impl aya::Pod for CgroupStatsRaw {}

pub struct Observer {
    bpf: Option<Ebpf>,
    /// Previous egress stats for delta calculation.
    prev_stats: std::collections::HashMap<u32, CgroupStatsRaw>,
    /// Previous ingress stats for delta calculation.
    prev_stats_ingress: std::collections::HashMap<u32, CgroupStatsRaw>,
    /// The cosmic dragon architecture, Layer 2: cgroup ID → process identity resolver.
    /// Refreshed lazily via `maybe_refresh()` before each summary print.
    identity: IdentityMap,
}

impl Observer {
    /// Attach with the verbose trace surfaced on stderr (NIGHT-boost-6
    /// renamed `attach_quiet(!verbose)` — a double negative — into the
    /// same forward contract `Limiter::attach(verbose)` carries).
    ///
    /// `-v` traces the full attach anatomy: object size, kernel
    /// release, load timing, the loaded map inventory, and the total
    /// attach cost — all before the alt screen takes over in the
    /// eagle-eyes path, so the diagnostics are never swallowed by the
    /// TUI. Silent by default; stdout JSON stays clean.
    pub fn attach() -> Result<Self> {
        let started = std::time::Instant::now();
        // night-netrunner-2 (the Adaptive Orchestra): ONE probe, every
        // attach decision reads the struct — the floor law, the cgroup
        // mount, the capability proxy. The verbose lane opens with the
        // host's own answer (both layers), the refusal (if any) names
        // the fix — never a deep EPERM from inside a BPF syscall.
        let caps = crate::ebpf::host_caps::HostCaps::probe();
        crate::output::verbose::vlog_line!(&caps.trace_lines()[0]);
        crate::output::verbose::vlog_line!(&caps.trace_lines()[1]);
        if let Some(refusal) = caps.observer_refusal() {
            bail!(refusal);
        }

        let cgroup_path = caps
            .cgroup2_mount_path
            .clone()
            .unwrap_or_else(|| "/sys/fs/cgroup".to_string());

        crate::output::verbose::vlog!(
            "ebpf",
            "Loading embedded BPF observer object ({} bytes)",
            OBSERVER_ELF.len()
        );
        crate::output::verbose::vlog_line!(trace::kernel_line("ebpf", &kernel_release()));

        // NIGHT-hunt-30: alignment preflight — structurally impossible
        // with the AlignedElf embedding, kept so a future regression
        // fails with a one-line diagnosis instead of aya's opaque
        // "error parsing ELF data" on a healthy object.
        if let Some(violation) =
            crate::ebpf::embedded::alignment_violation(OBSERVER_ELF, "observer")
        {
            bail!("{violation}");
        }

        let load_started = std::time::Instant::now();
        let mut bpf = Ebpf::load(OBSERVER_ELF).context("Failed to load BPF object")?;

        // NIGHT-boost-6: the loaded map inventory in bpftool
        // vocabulary — the observer's whole contract is its two
        // counter maps, so -v shows exactly what loaded (ids, sizes,
        // capacities) before any traffic flows through them. Scoped
        // so the immutable borrows end before the program_mut
        // section below takes the object over.
        if crate::output::verbose::enabled() {
            crate::output::verbose::vlog_line!(trace::load_line(
                "ebpf",
                bpf.programs().count(),
                bpf.maps().count(),
                load_started.elapsed()
            ));
            for (name, map) in bpf.maps() {
                if let Some(info) = trace::map_info(map) {
                    let kind = info
                        .map_type()
                        .map(trace::map_type_name)
                        .unwrap_or("unknown");
                    crate::output::verbose::vlog_line!(trace::map_line(
                        "ebpf",
                        name,
                        info.id(),
                        kind,
                        info.key_size(),
                        info.value_size(),
                        info.max_entries()
                    ));
                }
            }
        }

        let cgroup_file =
            File::open(&cgroup_path).context("Failed to open cgroup root directory")?;

        // Load + attach egress observer
        let egress_prog: &mut CgroupSkb = bpf
            .program_mut("observe_egress")
            .context("BPF program 'observe_egress' not found")?
            .try_into()?;
        egress_prog.load()?;
        egress_prog
            .attach(
                cgroup_file.try_clone()?,
                CgroupSkbAttachType::Egress,
                CgroupAttachMode::default(),
            )
            .context("Failed to attach observe_egress")?;

        // Load + attach ingress observer
        let ingress_prog: &mut CgroupSkb = bpf
            .program_mut("observe_ingress")
            .context("BPF program 'observe_ingress' not found")?
            .try_into()?;
        ingress_prog.load()?;
        ingress_prog
            .attach(
                cgroup_file,
                CgroupSkbAttachType::Ingress,
                CgroupAttachMode::default(),
            )
            .context("Failed to attach observe_ingress")?;

        // The attach verdict rides the ok tier, not the grey trace
        // tier — it is the "it works" confirmation (the status word
        // law), still gated on the verbose lane.
        if crate::output::verbose::enabled() {
            eprintln_safe!(
                "{}",
                crate::output::ok(&format!(
                    "[ebpf] Observer attached to {cgroup_path} (egress + ingress) in {}ms",
                    trace::ms(started.elapsed())
                ))
            );
            eprintln_safe!(
                "{}",
                crate::output::ok("[ebpf] Monitoring traffic for all processes")
            );
        }

        Ok(Observer {
            bpf: Some(bpf),
            prev_stats: std::collections::HashMap::new(),
            prev_stats_ingress: std::collections::HashMap::new(),
            identity: IdentityMap::new(),
        })
    }

    /// Borrow the identity map (read-only) for label rendering.
    pub fn identity(&self) -> &IdentityMap {
        &self.identity
    }

    /// Force-refresh the identity map. Returns the number of cgroups resolved.
    pub fn refresh_identity(&mut self) -> usize {
        self.identity.refresh()
    }

    /// Lazily refresh the identity map if its TTL has elapsed.
    /// Call this before printing a summary to ensure labels are fresh.
    pub fn maybe_refresh_identity(&mut self) -> bool {
        self.identity.maybe_refresh()
    }

    /// Read a cgroup stats map by name. Returns (cgroup_id, stats) pairs.
    ///
    /// NIGHT-optimized-2: `read_counters` and `read_counters_ingress`
    /// were byte-identical except for the map name — one reader now
    /// carries the one contract, and the error messages name the map
    /// that failed (the old "map not found" told neither which one).
    fn read_stats_map(&self, map_name: &str) -> Result<Vec<(u32, CgroupStatsRaw)>> {
        let bpf = self.bpf.as_ref().context("BPF not loaded")?;
        let map: BpfHashMap<_, u32, CgroupStatsRaw> =
            BpfHashMap::try_from(bpf.map(map_name).context("map not found")?)
                .context(format!("Failed to access {map_name} map"))?;

        let mut results = Vec::new();
        for (key, value) in map.iter().flatten() {
            results.push((key, value));
        }
        Ok(results)
    }

    /// Per-socket lifetime bytes for exactly the cookies the
    /// ConnectionMap resolved (NIGHT-boost-26): POINT lookups, not a
    /// map iteration — the /proc walk knows the live socket set (tens
    /// to low hundreds), the LRU maps can hold thousands including
    /// stale entries, so a join keyed on the known set costs a few
    /// hundred syscalls where an iteration would cost thousands per
    /// frame. Sockets whose maps hold no entry (or zero bytes) are
    /// simply absent from the result — absence is the renderer's
    /// "no figures" signal, never a fabricated zero the hunt-22
    /// contract bans.
    ///
    /// The typed [`BpfHashMap`] handle opens LRU maps fine (aya's
    /// own try_from contract covers the LRU variant); the error
    /// contract mirrors the cgroup reads — a broken map propagates
    /// (the one-frame-tolerance caller folds an empty join, the
    /// leaderboard keeps its rows), a missing KEY is Ok(None).
    pub fn socket_bytes(
        &self,
        cookies: &[u64],
    ) -> Result<std::collections::HashMap<u64, SocketBytes>> {
        let bpf = self.bpf.as_ref().context("BPF not loaded")?;
        let ul_map: BpfHashMap<_, u64, u64> =
            BpfHashMap::try_from(bpf.map("socket_counters").context("map not found")?)
                .context("Failed to access socket_counters map")?;
        let dl_map: BpfHashMap<_, u64, u64> = BpfHashMap::try_from(
            bpf.map("socket_counters_ingress")
                .context("map not found")?,
        )
        .context("Failed to access socket_counters_ingress map")?;

        let mut out = std::collections::HashMap::with_capacity(cookies.len());
        for &cookie in cookies {
            // KeyNotFound is the honest "no entry yet" (the socket has
            // moved nothing since attach); any other error propagates
            // with the map named — the optimized-2 contract.
            let ul = match ul_map.get(&cookie, 0) {
                Ok(v) => v,
                Err(MapError::KeyNotFound) => 0,
                Err(e) => {
                    return Err(anyhow::Error::new(e)
                        .context(format!("socket_counters lookup for cookie {cookie} failed")));
                }
            };
            let dl = match dl_map.get(&cookie, 0) {
                Ok(v) => v,
                Err(MapError::KeyNotFound) => 0,
                Err(e) => {
                    return Err(anyhow::Error::new(e).context(format!(
                        "socket_counters_ingress lookup for cookie {cookie} failed"
                    )));
                }
            };
            if dl != 0 || ul != 0 {
                out.insert(cookie, SocketBytes { dl, ul });
            }
        }
        Ok(out)
    }

    /// Read counters (egress + ingress), compute deltas, return summary.
    pub fn poll_and_summarize(&mut self) -> Result<CounterSummary> {
        let current_egress = self.read_stats_map("cgroup_counters")?;
        // NIGHT-optimized-2: the ingress read used to swallow errors
        // (`unwrap_or_default`) — asymmetric with the egress line
        // directly above, and the exact "fabricated absence"
        // anti-pattern the hunt-22 contract banned on the limiter
        // surface: an unreadable ingress map rendered as
        // "download: 0" while download flowed. Both counter families
        // now share one propagation contract. (Unreachable-difference
        // analysis: after detach() both reads fail identically, and
        // the embedded object always defines both maps — the lenient
        // branch could only ever mask real corruption.)
        let current_ingress = self.read_stats_map("cgroup_counters_ingress")?;
        let mut summary = CounterSummary::default();

        // Process egress (upload) deltas
        for (cgroup_id, stats) in &current_egress {
            let prev = self.prev_stats.get(cgroup_id).copied().unwrap_or_default();
            let delta_packets = wrap_coherent_delta(stats.packets, prev.packets);
            let delta_bytes = wrap_coherent_delta(stats.bytes, prev.bytes);

            if delta_packets > 0 {
                // Saturating, not `+=`: the boost-16 discipline the
                // session path already rides. Each delta is bounded
                // below the coherence half-space (delta.rs), but two
                // half-space deltas ADD past u64::MAX arithmetically —
                // a debug build would panic on the plain add, a
                // release build would wrap the machine-wide total to
                // a small number. Saturated at the ceiling, the total
                // reads as the honest maximum the display ladder
                // renders ("18.4 EB"); unreachable without nine
                // orders of magnitude past any deployed link, pinned
                // so it can never regress to the plain add.
                summary.total_packets = summary.total_packets.saturating_add(delta_packets);
                summary.total_bytes = summary.total_bytes.saturating_add(delta_bytes);
                summary.cgroups.push(CgroupDelta {
                    cgroup_id: *cgroup_id,
                    packets: delta_packets,
                    bytes: delta_bytes,
                    total_bytes: stats.bytes,
                    ingress_packets: 0,
                    ingress_bytes: 0,
                    ingress_total_bytes: 0,
                });
            }
        }

        // Dense-host merge index (NIGHT-think-like-light-years-3): the
        // ingress merge below used a linear find over the egress-built
        // vector — O(egress x ingress) per poll, the one superlinear
        // spot in the poll path (~8.4M comparisons at the 4096-entry
        // map ceiling, both maps full). A u32 -> position map makes
        // the merge O(n) with the vector's order byte-identical
        // (egress walk order, ingress-only rows appended). Keys inside
        // one direction's map iteration are unique, so a pushed row
        // is never looked up again — no index write-back needed.
        let position: std::collections::HashMap<u32, usize> = summary
            .cgroups
            .iter()
            .enumerate()
            .map(|(i, c)| (c.cgroup_id, i))
            .collect();

        // Merge ingress (download) deltas into existing cgroups
        for (cgroup_id, stats) in &current_ingress {
            let prev = self
                .prev_stats_ingress
                .get(cgroup_id)
                .copied()
                .unwrap_or_default();
            let delta_packets = wrap_coherent_delta(stats.packets, prev.packets);
            let delta_bytes = wrap_coherent_delta(stats.bytes, prev.bytes);

            if delta_packets > 0 {
                // The ingress twin of the saturating discipline above
                // (the egress totals' own comment names the law).
                summary.total_ingress_packets =
                    summary.total_ingress_packets.saturating_add(delta_packets);
                summary.total_ingress_bytes =
                    summary.total_ingress_bytes.saturating_add(delta_bytes);

                if let Some(&i) = position.get(cgroup_id) {
                    let entry = &mut summary.cgroups[i];
                    entry.ingress_packets = delta_packets;
                    entry.ingress_bytes = delta_bytes;
                    entry.ingress_total_bytes = stats.bytes;
                } else {
                    summary.cgroups.push(CgroupDelta {
                        cgroup_id: *cgroup_id,
                        packets: 0,
                        bytes: 0,
                        total_bytes: 0,
                        ingress_packets: delta_packets,
                        ingress_bytes: delta_bytes,
                        ingress_total_bytes: stats.bytes,
                    });
                }
            }
        }

        // Update prev_stats
        self.prev_stats.clear();
        for (cgroup_id, stats) in current_egress {
            self.prev_stats.insert(cgroup_id, stats);
        }
        self.prev_stats_ingress.clear();
        for (cgroup_id, stats) in current_ingress {
            self.prev_stats_ingress.insert(cgroup_id, stats);
        }

        // Refresh identity map if stale
        self.maybe_refresh_identity();

        Ok(summary)
    }

    pub fn detach(&mut self) {
        self.bpf = None;
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        self.bpf = None;
    }
}

#[derive(Debug, Default)]
pub struct CounterSummary {
    pub total_packets: u64,
    pub total_bytes: u64,
    pub total_ingress_packets: u64,
    pub total_ingress_bytes: u64,
    pub cgroups: Vec<CgroupDelta>,
}

/// Per-socket lifetime bytes joined onto one endpoint row
/// (NIGHT-boost-26, the 2.4 frontier item): `dl` reads the ingress
/// (download) cookie map, `ul` the egress (upload) one — both since
/// monitor attach, the same session horizon the table's TOTAL column
/// and the footer's census carry. Absence (no entry in the join
/// result) means "no figures", never zero-as-fact.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SocketBytes {
    /// Lifetime download bytes (the receiving socket's ingress map).
    pub dl: u64,
    /// Lifetime upload bytes (the sending socket's egress map).
    pub ul: u64,
}

#[derive(Debug, Clone)]
pub struct CgroupDelta {
    pub cgroup_id: u32,
    /// Upload packets since the previous poll.
    pub packets: u64,
    /// Upload bytes since the previous poll.
    pub bytes: u64,
    /// Lifetime upload bytes (the map counter since attach).
    pub total_bytes: u64,
    /// Download packets since the previous poll.
    pub ingress_packets: u64,
    /// Download bytes since the previous poll.
    pub ingress_bytes: u64,
    /// Lifetime download bytes (the ingress map counter since
    /// attach). improve-13 precision: the filtered monitor's
    /// "lifetime" row previously summed `ingress_bytes` (a per-poll
    /// delta) with `total_bytes` (a lifetime figure) — a mixed-
    /// horizon number that shrank frame over frame on a 1s refresh;
    /// the honest lifetime needs the ingress map's own cumulative
    /// counter, the exact twin of `total_bytes`.
    pub ingress_total_bytes: u64,
}

// NIGHT-improve-1 phase 3: the embedded-object pins live under the
// single test/ tree (cosmostrix Pattern C), #[path]-wired across
// trees exactly like the limiter policy pins.
#[cfg(test)]
#[path = "../../test/ebpf/embedded_object_tests.rs"]
mod embedded_object_tests;

// NIGHT-improve-29: the observer's atomic stats core (ebpf/src/
// stats.rs — the same file the BPF object builds, the math.rs
// discipline) is pinned rootlessly by test/ebpf/stats_smp_tests.rs:
// real threads against ONE shared entry, the exact production
// sharing shape aya's get_ptr_mut creates on every multi-CPU host.
#[cfg(test)]
#[path = "../../test/ebpf/stats_smp_tests.rs"]
mod stats_smp_tests;

// ── the wrap-coherent counter delta (NIGHT-lts-5) ────────────────────

// The counter-delta family lives in the delta sibling (split from
// here when the NIGHT-total-lts-5 eviction-restart discriminator
// pushed this file past the owner's 500-LOC cap — the
// connections/parse.rs precedent): the wrap-coherent subtraction,
// the half-space restart discriminator, and the family's pins.
mod delta;

use delta::wrap_coherent_delta;
