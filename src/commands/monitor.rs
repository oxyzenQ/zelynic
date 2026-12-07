// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Monitor command handlers — status, eagle-eyes (the list-apps
//! discovery surface lives in commands/list_apps.rs since
//! NIGHT-master-4's LOC-cap split).

use crate::output::print_json;
use anyhow::Result;

/// Handle `zelynic status` — show active limits + watchdog.
#[cfg(feature = "ebpf")]
pub fn handle_status(json: bool) -> Result<()> {
    use crate::ebpf::display::{status_clean_lines, status_stale_lines};
    use crate::ebpf::limiter::{Limiter, pin_dir_has_files, terminal_width};

    super::ensure_root()?;

    // night-focus-1 (P3): the -v contract names a diagnostic trace —
    // target resolution, policy writes, the BPF lifecycle. None of
    // that exists on this query lane (read-only map loads only), so
    // the flag answers with the house one-stderr-line honesty the
    // ignored notes carry instead of rendering output byte-identical
    // to a non-verbose run.
    crate::output::verbose::vlog_line!(
        "verbose: nothing to trace on this lane (status is a query surface)"
    );

    if !pin_dir_has_files() {
        if json {
            // S1: the hand-written lane — the clean verdict is a
            // fixed document, so the writer IS the literal. Same
            // bytes the json! macro emitted before the derive stack
            // left the graph.
            print_json("{\"watchdog\":\"clean\",\"active_limits\":0,\"limits\":[]}");
        } else {
            // NIGHT-engrave-5: the clean verdict carries the flagship
            // chrome (title bar, breathing gap, stamp) — one grey
            // line inside the frame, not a bare sentence under the
            // prompt.
            for line in status_clean_lines(terminal_width()) {
                println_safe!("{line}");
            }
        }
        return Ok(());
    }

    if !Limiter::is_pinned() {
        if json {
            // S1: the stale-pins verdict, the same fixed-document
            // literal treatment (bytes unchanged).
            print_json("{\"error\":\"stale pins detected\",\"hint\":\"run 'zelynic recover'\"}");
        } else {
            // NIGHT-engrave-5: the warning state carries the same
            // chrome — warn yellow for the finding, suggestion white
            // for the recovery command.
            for line in status_stale_lines(terminal_width()) {
                println_safe!("{line}");
            }
        }
        return Ok(());
    }

    let mut limiter = Limiter::open_pinned()?;
    limiter.refresh_identity();

    // NIGHT-hunt-30 (the session's core find — "the brave on status
    // should gone but this need manual"): status IS a daemon visit.
    // The lazy sweep used to ride only the apply family, so an
    // expired `--during` row sat in the maps as an "awaiting sweep"
    // row — counted as an ACTIVE limit, rendered with its stale
    // rate, and needing a manual unstrict to die — while the owner
    // checked `status` again and again watching it not leave (the
    // kernel had already stopped policing it; only the ROW was
    // stale). The "CLI is the daemon" law, completed: the visit the
    // owner uses to CHECK state is the visit that collects what the
    // clock says is dead. Try-lock, never block: another operation
    // holding the lock simply means this render shows the
    // "awaiting sweep" wording honestly (the sweep's own unstrict
    // traces on stderr name what was collected, the audit trail the
    // applies already print).
    let _sweep_lock = crate::ebpf::lock::acquire().ok();
    if _sweep_lock.is_some() {
        limiter.sweep_expired_windows_best_effort();
        // NIGHT-hunt-43: the zombie-policy sweep joins the visit —
        // a cgroup that died with its policy standing is collected
        // by the same law (the policy census sweep keeps state a
        // LIVE policy names; the zombie's policy is exactly that
        // proof, so the two-signal walk here is the only automatic
        // collector it will ever meet — until now its ghost row
        // waited for a manual 'zelynic recover'). Ordered before
        // the census sweep: the census pass then also mops up any
        // state a FAILED zombie reclaim just orphaned.
        limiter.sweep_zombie_policies();
        // NIGHT-hunt-34: the orphan-census sweep joins the visit —
        // the census-bounded state a failed or interrupted reclaim
        // left behind is collected by the same law (the rings feed
        // the baseline panel; a ghost ring must not outlive the
        // visit that could have swept it).
        limiter.sweep_census_orphans();
    }

    // night-frontier-Z3 (the drift alarm's read mouth): the visit
    // the owner uses to CHECK state is the visit that verifies the
    // container lanes' pinned identities — one stat() per pin, the
    // STALE warning where a silent corpse used to sit, a ghost pin
    // (no policy behind it) dropped by the same law the census
    // sweeps own. Best-effort: a failed policy read skips the alarm
    // (a warning lane never fails the visit; the render below owns
    // the read-failure verdict), and the warnings ride stderr so the
    // frame and the JSON contract on stdout stay byte-stable.
    {
        use crate::ebpf::limiter::Direction;
        if let (Ok(dl), Ok(ul)) = (
            limiter.read_policies_public(Direction::Download),
            limiter.read_policies_public(Direction::Upload),
        ) {
            let live: std::collections::HashSet<u32> = dl
                .iter()
                .map(|(id, _)| *id)
                .chain(ul.iter().map(|(id, _)| *id))
                .collect();
            crate::ebpf::identity::drift::status_visit(&live);
        }
    }

    if json {
        limiter.print_status_json()?;
    } else {
        // NIGHT-hunt-22: a failed map read surfaces as a non-zero
        // exit — never rendered as "Active limits: none".
        limiter.print_status()?;
    }

    // night-audit-8 (the hunt-43 audit's third named residual, the
    // owner's call: all residuals closed): the no-residue ladder
    // joins the status visit — a sweep that took the LAST policies
    // used to leave the empty skeleton pinned until the next
    // u/recover/apply-era came to unpin or reuse it (the ladder
    // belonged to the removal family; status never carried it).
    // The same verified-zero contract cleanup and recover own: the
    // count is READ, never assumed (NIGHT-hunt-20 — a read failure
    // keeps the pins and warns, so a transient error cannot tear
    // down enforcement), and it runs only under the sweep lock this
    // visit already holds — a concurrent operation's own family
    // ladder owns the moment instead.
    if _sweep_lock.is_some() {
        super::cleanup::unpin_if_no_policies(&limiter)?;
    }
    Ok(())
}

/// Handle `zelynic eagle-eyes` — the unified live monitor
/// (NIGHT-boost-1: observe + top merged into one surface).
///
/// Always live (NIGHT-hunt-12): the box refreshes until the user
/// quits (q is the only quit key, NIGHT-hunt-16). `interval`
/// (NIGHT-hunt-7) is the refresh cadence, 1s..60s via
/// `--interval` (default 1s — realtime precision); it drives the
/// render loop's beat scheduler AND the BPF poll, while the rate
/// math divides each frame's deltas by the MEASURED poll-to-poll
/// span (NIGHT-lts-3) — the honest denominator, not the nominal
/// cadence the scheduler only approximates.
///
/// The smooth open (NIGHT-boost-25): the terminal session opens
/// before the BPF load — the alt screen and a quiet loading frame
/// arrive with the Enter key, the load runs under the frame, and
/// the first live frame rewrites it in place (the one-row morph,
/// see render/loading.rs). `-v` keeps the trace-first sequence (the
/// attach diagnostics print on the main screen, where they survive
/// the TUI).
///
/// The positional TARGETS spec is autodetected per Target::parse
/// (digits = cgroup ID, the display prefix cg:73386 round-trips
/// (NIGHT-boost-37), else process name) and re-resolved against
/// the live identity map every frame, so apps started mid-session
/// appear on the next refresh. One token resolving to one cgroup
/// takes the deep focus view; more take the filtered ranked table;
/// none take the full session leaderboard (NIGHT-boost-5): ranking
/// and the total column ride the per-cgroup bytes accumulated since
/// the monitor started, rows persist across quiet frames, and rank 1
/// wears the static champion red (NIGHT-boost-14 retired the
/// takeover blink) — the row budget equals the terminal height
/// (no --limit, no cap).
/// Smooth open (NIGHT-boost-25) + the interactive-stdio gate
/// (NIGHT-boost-28): the session opens only on a fully interactive
/// stdio pair — piped/redirected stdout refuses before any terminal
/// state or BPF work, the branded error teaching the scripted-output
/// alternative (`status --print-json`).
#[cfg(feature = "ebpf")]
pub fn handle_eagle_eyes(targets: Option<&str>, interval: Option<&str>, deep: bool) -> Result<()> {
    use crate::ebpf::connections::ConnectionMap;
    use crate::ebpf::limiter::Target;
    use crate::ebpf::loader::{Observer, SocketBytes};
    use crate::ebpf::render::{
        BaselineLane, FrameGeometry, ScrollState, SessionState, loading_frame, render_eagle_eyes,
    };
    use crate::terminal;
    use std::collections::HashMap;
    use std::time::Duration;

    // Input validation first (fail-fast, no privileges needed): the
    // refresh-interval string and the target spec are pure parsing —
    // a typo surfaces its did-you-mean tip before the root
    // requirement, the same parse-before-execute ladder as the
    // strict handlers (smoke-run find).
    let interval_secs = match interval {
        Some(s) => crate::ebpf::limiter::parse_monitor_interval(s)?,
        None => 1,
    };
    // Target parsing is owned by the depth handler's shared spec
    // parser (NIGHT-master-1 extracted it there) — both eagle-eyes
    // modes speak the same '/'-separated grammar.
    let tokens: Vec<Target> = match targets {
        Some(spec) => super::eagle::parse_target_spec(spec)?,
        None => Vec::new(),
    };

    super::ensure_root()?;

    // ── NIGHT-dinner-18: the launch-time existence gate ───────────────
    //
    // The verifier-lineage mandate (the eBPF kernel's verifier rejects
    // a program it cannot prove; the CLI holds the same line at the
    // door): a spec that NAMES targets must find them, or fail. The
    // owner's fatal find: `sudo zelynic ee typo` opened the fullscreen
    // TUI for a target that never existed — the miss lived only in a
    // frame note (and a dead cgroup id did not even get that), so a
    // typo read as a calm session to every script and every skimming
    // human. The strict family already refuses this shape
    // (dinner-11); the depth report joined it above; the live monitor
    // now completes the set.
    //
    // Placement is deliberate, three rungs deep in the ladder: parse
    // validation stays first (a hollow spec or a typo'd interval
    // surfaces before the privilege ask), the resolution runs AFTER
    // the root guard (the /proc walk behind the identity map reads
    // other users' /proc/<pid>/cgroup — a rootless walk would
    // false-negative on exactly the multi-user hosts a server
    // deployment targets), and BEFORE the interactive-stdio gate (a
    // piped `sudo zelynic ee typo | grep` deserves the target error,
    // not the TTY refusal — the command is wrong regardless of where
    // its output would go).
    //
    // A PARTIAL miss still opens the session: the frame's per-frame
    // re-resolution renders the unresolved names in place (the same
    // partial-miss contract the depth report owns — the hits render,
    // the misses are named), and apps started mid-session appear on
    // the next refresh. Only a spec that resolved to NOTHING is
    // refused — same builder, same tip grammar, same exit 1 as the
    // strict family.
    if !tokens.is_empty() {
        let spec = targets.unwrap_or_default();
        let mut identity = crate::ebpf::identity::IdentityMap::new();
        identity.refresh();
        let (_, misses) = super::eagle::resolve_live_targets(&tokens, &identity);
        if misses.len() == tokens.len() {
            // night-total-hardening-1 (the owner's live-run find): a
            // '::'-shaped spec is the unified verbs' separator muscle
            // memory half-migrated — eagle-eyes lists ride '/' — and
            // the no-match error used to leave the user to guess
            // that from the grammar docs alone. The tip names the
            // separator exactly when the spec smells like the wrong
            // one; a plain typo'd name keeps the discovery tip only.
            let mut tips = vec![super::TIP_LIST_APPS.to_string()];
            if spec.contains("::") {
                tips.push(
                    "eagle-eyes targets separate with '/' — e.g. 'zelynic ee brave/electron'"
                        .to_string(),
                );
            }
            return Err(super::target_no_match_error(
                format!("No live cgroup matches '{spec}' — nothing to watch"),
                &tips,
            ));
        }
    }

    // NIGHT-boost-28: the interactive-stdio gate, before any terminal
    // state or BPF work — `sudo zelynic ee | grep` is the owner's
    // fatal (stdin TTY + stdout pipe raw-moded the real terminal and
    // spun forever as root; see terminal::require_interactive).
    // Placed after the root guard so the unprivileged piped probe
    // still teaches sudo first (the surface pin's contract).
    terminal::require_interactive()?;

    // The cadence as a Duration, before the smooth open composes the
    // loading frame's status line with it.
    let interval = Duration::from_secs(interval_secs);

    // ── The smooth open (NIGHT-boost-25) ──────────────────────────────
    //
    // The old sequence ran the whole BPF load on the MAIN screen:
    // blank dead air for the verifier's duration, then the alt screen
    // switched and the full bright frame painted in one burst — the
    // flashy, eye-straining transition the owner audited. The default
    // path now opens the terminal session FIRST (the alt screen and
    // the loading frame arrive with the Enter key) and runs the load,
    // the identity walk, and the opening poll UNDER that frame; the
    // first live frame then rewrites the loading frame in place — no
    // clear, no blank flash — with the note row (`loading observer…`
    // -> `waiting for traffic…`) as the one visible change (see
    // render/loading.rs, the morph pin). A load failure drops the
    // session: ALT_EXIT restores the main screen and the branded
    // error prints on it.
    //
    // -v keeps the trace-first sequence (the NIGHT-boost-6 contract):
    // stderr writes during the alt screen would garble the live
    // frame, so the attach trace prints on the main screen where it
    // survives the TUI — the trace IS the loading feedback there, and
    // the session opens with no prelude.
    //
    // The opening poll seeds the delta baseline on both paths; its
    // summary is discarded on purpose (the pre-existing horizon
    // contract: bytes between attach and the first frame stay out of
    // the session ledger).
    let mut observer;
    let monitor = if crate::output::verbose::enabled() {
        observer = Observer::attach()?;
        observer.refresh_identity();
        crate::output::verbose::vlog!("ebpf", "{} cgroups resolved", observer.identity().len());
        let first = observer.poll_and_summarize()?;
        crate::output::verbose::vlog!(
            "ebpf",
            "first poll: {} cgroups with traffic since attach",
            first.cgroups.len()
        );
        terminal::Monitor::open(|_, _| Vec::new())?
    } else {
        let monitor = terminal::Monitor::open(|w, h| {
            loading_frame(
                interval,
                FrameGeometry {
                    width: w,
                    height: h,
                },
            )
        })?;
        observer = Observer::attach()?;
        observer.refresh_identity();
        let _ = observer.poll_and_summarize()?;
        monitor
    };

    // Eagle-eyes detail (NIGHT-hunt-8): per-cgroup process/socket
    // detail, TTL-cached inside the map so 1s frames reuse the scan.
    // NIGHT-improve-2: the closure builds the frame's logical lines;
    // the session loop's diff engine emits only what changed.
    //
    // The session leaderboard (NIGHT-boost-5) lives OUTSIDE the
    // closure: each frame folds its deltas in, so the ranked table
    // renders from what apps accumulated since the monitor started —
    // rows persist across quiet frames (a one-second hush no longer
    // wipes the board to "waiting for traffic…"), and a transient
    // map-read error renders one em-dash frame, not a collapse.
    let mut conns = ConnectionMap::new();
    let mut session = SessionState::new();
    // EAGLE EYES V2 (NIGHT-improve-1a): the baseline lane — the
    // ring lens + the learned state, the monitor's second memory.
    // Refreshed once per frame beside the observer poll: it reads
    // the pinned ring maps (fail-soft — nothing pinned renders no
    // baseline, the absent-lens contract), folds each completed
    // window into the per-policy-root EMA, and hands the renderers
    // the verdicts. A read that fails clears the learned state
    // (enforcement gone resets the baseline; see render/baseline.rs
    // for the full lifecycle contracts).
    let mut baseline = BaselineLane::new();
    // The session clock (NIGHT-boost-17, improve-27): starts at
    // monitor launch, reads out as the grey `uptime 1m:10s` line
    // below the footer on every frame — the horizon the leaderboard's
    // accumulated totals span.
    let started = std::time::Instant::now();
    // The rate-math clock (NIGHT-lts-3): the measured poll-to-poll
    // span — seeded after the opening poll, re-armed only on a
    // SUCCESSFUL poll. A transient map-read error folds an empty
    // frame (the one-frame tolerance below) and leaves the baseline
    // untouched, so the recovery frame's double-wide delta divides
    // by a double-wide span — the nominal-interval era doubled the
    // very spike it was recovering from.
    let mut last_poll = std::time::Instant::now();
    // night-improve-58: the scroll state — the six-key interactive
    // contract's memory (which section the arrows steer, each
    // section's window). Owned HERE, outside the render closure:
    // the loop's classified actions arrive as the closure's second
    // argument, the closure steps the state, the renderers clamp
    // the windows against the rows the frame actually holds. The
    // resting state (top process focused, both windows at their
    // tops) renders the same frame the pre-scroll monitor owned,
    // plus the focus marker the key map earns.
    let mut scroll = ScrollState::new();
    // night-private-research-7: the previous join's ABSOLUTE cookie
    // counters — the differencing baseline the fold below subtracts
    // to turn the cookie maps' since-attach totals into per-frame
    // movers. Bounded by the current census's cookie set (the loader
    // only returns the cookies the walk resolved; a dead socket's
    // cookie leaves with the next refresh).
    let mut join_prev: HashMap<u64, SocketBytes> = HashMap::new();
    monitor.run(interval, |lines, action| {
        // One-frame tolerance, not a swallow bug (NIGHT-optimized-2
        // audit): the opening poll below hard-failed on any broken
        // map, so an Err here is a transient read. unwrap_or_default
        // folds an EMPTY frame — the leaderboard keeps every row it
        // ranked with em-dash rates; prev_stats inside the observer
        // is only rewritten on success, so the next good frame's
        // delta spans the skipped interval — no data loss, no double
        // count. Propagating here instead would kill the live TUI on
        // a single hiccup.
        let span = last_poll.elapsed();
        let summary = match observer.poll_and_summarize() {
            Ok(s) => {
                last_poll = std::time::Instant::now();
                s
            }
            Err(_) => Default::default(),
        };
        conns.maybe_refresh();
        // NIGHT-boost-26 (per-endpoint byte attribution, the 2.4
        // frontier): the join. The ConnectionMap's /proc walk resolved
        // each held socket's kernel cookie (pidfd_getfd + SO_COOKIE);
        // the loader point-looks-up the BPF cookie maps for exactly
        // that set (tens of syscalls, not a map iteration).
        //
        // night-private-research-7 (arrival rates): the join is now
        // DIFFERENCED before it parks — the cookie maps carry
        // ABSOLUTE counters since attach, and a raw install made every
        // endpoint suffix a since-attach total the reader had to
        // mentally divide by a window that was not on screen (the
        // owner's transcript read `[dl 771.1 KB]` as a rate and
        // concluded the limit was bypassed — it was not; the arrival
        // rate was 257 KB/s against a 200 KB/s policy and the drops
        // were booked the whole time). The fold keeps only THIS
        // FRAME's movers (either direction nonzero); the renderers
        // divide by the measured span, the same denominator the rate
        // columns use — every dl/ul figure on screen is per-second
        // over the same window.
        //
        // The fold is untied from the poll on purpose: the baseline
        // above advances on every SUCCESSFUL join read, so the delta
        // always spans exactly the gap between joins — an Err keeps
        // the previous movers (stale by one frame, the leaderboard's
        // own tolerance), and the rare poll-ok-join-err-recovery
        // frame renders a numerator that spans two join gaps over a
        // one-gap span — an UNDERESTIMATE, the safe direction: this
        // pass exists so the family never shows a fake burst above
        // the policy.
        let cookies = conns.socket_cookies();
        if !cookies.is_empty()
            && let Ok(bytes) = observer.socket_bytes(&cookies)
        {
            let movers: HashMap<u64, SocketBytes> = bytes
                .iter()
                .filter_map(|(cookie, now)| {
                    let prev = join_prev.get(cookie).copied().unwrap_or_default();
                    let frame = SocketBytes {
                        dl: now.dl.saturating_sub(prev.dl),
                        ul: now.ul.saturating_sub(prev.ul),
                    };
                    (frame.dl > 0 || frame.ul > 0).then_some((*cookie, frame))
                })
                .collect();
            conns.apply_socket_bytes(movers);
            join_prev = bytes;
        }
        // The lane refresh rides the same frame as the observer
        // poll: two pin opens and a schema check per frame, trivial
        // next to the poll it joins (the lens lifecycle contracts
        // live in render/baseline.rs's header).
        baseline.refresh();
        // NIGHT-hunt-34: the panel's retire_dead, the render twin
        // of the session board's own law — a policy root with no
        // identity entry AND no window traffic for a 3-frame grace
        // hides its verdict row (display-only; render/baseline.rs
        // owns the why). Rides AFTER the refresh so the streaks
        // judge the read's own key set, fed by the frame's summary
        // and the observer's identity, which the poll above lazily
        // refreshed this frame.
        baseline.retire_dead(observer.identity(), &summary);
        // night-improve-58: the classified action steps the scroll
        // state BEFORE the render (the loop forced this beat for
        // exactly this action — the scroll answers at the wake
        // cadence, not the interval's).
        scroll.apply(action);
        render_eagle_eyes(
            lines,
            &summary,
            &tokens,
            observer.identity(),
            Some(&conns),
            interval,
            span,
            &mut session,
            &baseline,
            started.elapsed(),
            &mut scroll,
            deep,
        );
    });

    observer.detach();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parse-before-execute contract (live smoke-run find): a typo'd
    /// refresh-interval string must surface its did-you-mean tip BEFORE
    /// the privilege guard, matching the strict handlers' ladder and
    /// clap's own argument validation order.
    ///
    /// Safe on any uid: the interval error returns before ensure_root(),
    /// so the test never reaches observer attach even as root.
    #[cfg(feature = "ebpf")]
    #[test]
    fn duration_typo_surfaces_before_root_guard() {
        let err =
            handle_eagle_eyes(None, Some("3min"), false).expect_err("typo'd interval must fail");
        let msg = format!("{err}");
        assert!(
            msg.contains("Invalid duration '3min'"),
            "duration error must lead, got: {msg}"
        );
        assert!(
            msg.contains("tip: a similar value exists: '3m'"),
            "typo tip must ride along, got: {msg}"
        );
        assert!(
            !msg.contains("root required"),
            "duration error must precede the root guard, got: {msg}"
        );
    }

    /// Interval bounds (NIGHT-hunt-7): the 1s..60s window is enforced
    /// BEFORE the privilege guard, same fail-fast ladder as interval
    /// typo parsing. Safe on any uid: both bounds return before
    /// ensure_root(), so the test never attaches an observer.
    #[cfg(feature = "ebpf")]
    #[test]
    fn interval_bounds_surface_before_root_guard() {
        for bad in ["0", "61", "90s", "2m"] {
            let err = handle_eagle_eyes(None, Some(bad), false)
                .expect_err("out-of-range interval must fail");
            let msg = format!("{err}");
            assert!(
                msg.contains("must be between 1s and 60s"),
                "interval '{bad}' must name the bounds, got: {msg}"
            );
            assert!(
                !msg.contains("root required"),
                "interval error must precede the root guard, got: {msg}"
            );
        }
    }

    /// Target-spec validation (NIGHT-boost-1): a spec that reduces to
    /// nothing ('/' or ' // ') is a usage error BEFORE the root guard
    /// — same fail-fast ladder as the interval parsing above. Safe on
    /// any uid: the bail returns before ensure_root().
    #[cfg(feature = "ebpf")]
    #[test]
    fn empty_target_spec_surfaces_before_root_guard() {
        for bad in ["/", " // "] {
            let err =
                handle_eagle_eyes(Some(bad), None, false).expect_err("empty target spec must fail");
            let msg = format!("{err}");
            assert!(
                msg.contains("No targets in"),
                "spec '{bad}' must name the problem, got: {msg}"
            );
            assert!(
                !msg.contains("root required"),
                "spec error must precede the root guard, got: {msg}"
            );
        }
    }
}
