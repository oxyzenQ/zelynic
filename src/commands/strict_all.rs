// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The strict sweep lane (night-during's LOC-cap split of strict.rs:
//! the --during threading pushed the parent past the 500-line owner
//! cap, and the house split precedent moves HANDLERS out — this one
//! whole, its tests staying with the strict family's own).
//! NIGHT-improve-54: the lane is reached through `zelynic s --all`
//! now — the strict-all verb is retired (the ux redirect names
//! strict), but the handler is the machinery unchanged.

use anyhow::Result;

#[cfg(feature = "ebpf")]
use crate::commands::rates::resolve_rates;
#[cfg(feature = "ebpf")]
use crate::commands::safety::{is_dangerous_target, skipped_system_apps_note};
// NIGHT-hunt-30: the sweep carries the single's verification lane
// now — the probe orchestrator and its report family join the
// import set (strict.rs's own shape, one lane over).
#[cfg(feature = "ebpf")]
use crate::commands::{probe, probe_report};
// NIGHT-hunt-27: the sweep's saturation wording names the policy
// family's capacity — the userspace mirror of the eBPF-side map
// size (types.rs keeps it textually in sync with the pinned maps).
#[cfg(feature = "ebpf")]
use crate::ebpf::limiter::types::POLICY_MAP_CAPACITY as POLICY_CAP;

/// The `s --all` sweep lane — limit EVERY user app (the former
/// strict-all verb, NIGHT-improve-54).
/// System/dangerous apps are excluded unless --force-this.
/// NIGHT-blade-2: the sweep was born as limit-all, renamed
/// strict-all for the family symmetry, and merged into strict as
/// the --all lane.
#[cfg(feature = "ebpf")]
// improve-40 (schema v24): the bracket pair joins the sweep's
// payload — the same too-many-arguments posture the strict
// handlers carry. NIGHT-hunt-30: no_test joins it too
// (NIGHT-improve-54 renamed the CLI flag --no-probe -> --no-test;
// the internal lane keeps the same boolean).
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_strict_all(
    rate: Option<&str>,
    download: Option<&str>,
    upload: Option<&str>,
    force_this: bool,
    no_test: bool,
    bracket_flags: crate::commands::guarantee::BracketFlags<'_>,
    during: Option<&str>,
) -> Result<()> {
    use crate::ebpf::identity::IdentityMap;
    use crate::ebpf::limiter::{Limiter, Target, parse_during};

    // Input validation first (fail-fast, no privileges needed) — same
    // parse-before-execute ladder as the other strict handlers.
    // NIGHT-improve-30: the unified --force-this override (rate bounds
    // + blocklist inclusion in one flag).
    let rates = resolve_rates(rate, download, upload, force_this)?;

    if rates.download.is_none() && rates.upload.is_none() {
        return Err(anyhow::anyhow!(
            "No rate specified. Use positional rate or -d/-u options.\n  \
             tip: zelynic s --all 500kb"
        ));
    }

    // improve-40 (schema v24) / improve-40-b: the bracket joins
    // the sweep's parse-first ladder — one flag, every fleet row
    // carries it; the per-direction spellings ride the same struct.
    let bracket =
        crate::commands::guarantee::resolve_guarantee(bracket_flags, &rates, force_this, false)?;

    // night-during (schema v23): the sweep's own parse rung — the
    // fleet-wide window refuses before the identity walk.
    let during_spec = during.map(parse_during).transpose()?;

    super::ensure_root()?;

    // Get all apps from identity map. The walk rides OUTSIDE the
    // lock (the strict family's own shape one lane over: resolution
    // pre-lock, apply under it): the lock's scope is the APPLY, not
    // the probe — dinner-28, restructured by NIGHT-hunt-30. The
    // 2026-10-07 rider lesson is on the record here: the restructure
    // ADDED the apply-scoped acquire below while leaving this
    // function-wide one in place, and a non-blocking flock on a
    // second fd of the same file refuses its own process — every
    // strict-all died "another zelynic operation is in progress"
    // from 3abd7d4 until the supermassive legs ran the sweep again
    // (the root lanes the rootless CI can never reach).
    let mut identity = IdentityMap::new();
    identity.refresh();

    let mut user_apps: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    // NIGHT-hunt-Z3: the root row is position-refused like a
    // blocklisted app — its policy is the machine-wide catch-all,
    // and the comm blocklist only catches it when kthreadd happens
    // to win root's majority vote (a daemon in the root on a
    // no-systemd guest names the row and sails the sweep in).
    let root_id = crate::commands::safety::cgroupfs_root_id();
    let mut includes_root = false;

    for app in identity.all() {
        if app.comm.is_empty() {
            continue;
        }
        if is_dangerous_target(&app.comm) || Some(app.cgroup_id) == root_id {
            includes_root |= Some(app.cgroup_id) == root_id;
            if force_this {
                user_apps.push(app.comm.clone());
            } else {
                skipped.push(app.comm.clone());
            }
        } else {
            user_apps.push(app.comm.clone());
        }
    }
    if force_this && includes_root {
        crate::output::eprintln_warn_labeled(
            "Including the root cgroup — its policy catches every socket on the machine.",
        );
    }

    // Deduplicate (multiple cgroups may have same comm).
    user_apps.sort();
    user_apps.dedup();
    // The pre-apply "Limiting N app(s) to X" echo is gone with
    // NIGHT-improve-28 (the request lives in the shell history; the
    // enforced facts live in 'zelynic status'). NIGHT-improve-30
    // collapses the skipped surface to ONE warn line — the count and
    // the flag that includes them: the old bulleted roster re-printed
    // the safety blocklist on every sweep (a server lists dozens of
    // system apps). NIGHT-ux-3 rejoins the names: a count-only line
    // let `s --all` limit unbound (the host's DNS) while the user saw
    // "24 were skipped" and no name. The shared note (safety.rs)
    // states the skipped row count and the distinct comms behind it —
    // the first six when the roster does not all fit — and points at
    // --force-this for the lift; night-ux-4 dropped the note's
    // "(N total)" tail (the row count already leads the line).
    if !skipped.is_empty() {
        crate::output::eprintln_warn_labeled(&skipped_system_apps_note(&skipped));
    }

    if user_apps.is_empty() {
        // NIGHT-dinner-11: the no-match hard error, placed AFTER the
        // skip warning so an all-system box explains itself first —
        // the warn names the flag, the error names the verdict, and
        // a vacuous sweep (nothing enforced) is never a success.
        return Err(super::target_no_match_error(
            "No apps found to limit".to_string(),
            &[
                super::TIP_LIST_APPS.to_string(),
                "system apps need --force-this".to_string(),
            ],
        ));
    }

    // Build targets list.
    let targets: Vec<Target> = user_apps
        .iter()
        .map(|n| Target::ProcessName(n.clone()))
        .collect();

    // Attach + pin BPF programs (fire-and-forget: pins survive process
    // exit, no daemon). Unconditional for the same schema-ladder parity
    // as handle_strict_multi (NIGHT-hunt-21). The sweep keeps the
    // best-effort lane (NOT apply_group_atomic) on purpose:
    // the target list is a snapshot of list-apps, and an app that
    // exits between snapshot and write must not abort the fleet's
    // limits — the atomic contract belongs to the explicit colon
    // list, where every segment is the operator's own claim
    // (charger-core-2).
    // NIGHT-hunt-27: the sweep rides apply_group_sweep now — the
    // capacity-admitting twin. The old shape aborted the WHOLE
    // sweep at the policy family's 1024-row ceiling (leg 1025's
    // insert failure rolled back legs 1-1024): on a dense host —
    // the "host server padat" shape — strict-all refused
    // everything, every run, zero enforcement, contradicting the
    // best-effort contract two comments above. The twin admits
    // what fits (already-limited ids cost no new slot; fresh ids
    // up to the emptier map's free rows) and returns the skipped
    // count; the warn below names it, and the applied==0 error
    // paths keep the no-silent-no-op contract exact.
    //
    // NIGHT-hunt-30: the lock's scope is the APPLY, not the probe
    // (the single lane's dinner-28 contract, the sweep's own lane) —
    // the probe mutates no policy state, so the lock drops before
    // the window opens.
    let mut limiter;
    let applied;
    let saturated;
    // W1 (night-focus-3): the echo is named at the apply instant —
    // declared out here, built before the write (the
    // window_apply_echo contract).
    let window_line: Option<String>;
    {
        let _lock = crate::ebpf::lock::acquire()?;
        crate::ebpf::limiter::Limiter::attach()?;

        limiter = Limiter::open_pinned()?;
        window_line = during_spec.as_ref().map(|spec| {
            crate::ebpf::display::window_apply_echo(
                spec.duration_ns(),
                spec.raw_spelling(),
                crate::ebpf::limiter::wall_now_ns(),
            )
        });
        let (applied_count, saturated_count) =
            limiter.apply_group_sweep(&targets, &rates, &bracket, during_spec.as_ref())?;
        applied = applied_count;
        saturated = saturated_count;

        if applied == 0 {
            // NIGHT-hunt-27: the vacuous-sweep ladder. Saturated>0 with
            // applied==0 means the policy family is FULL and the sweep
            // enforced nothing — never a success, never the generic
            // no-match wording either (the apps ARE there; the ROOM is
            // not). Saturated==0 means every snapshot member resolved
            // to nothing between the walk and the write (the stale
            // snapshot race) — the no-match contract the group
            // lane owns, dinner-11.
            if saturated > 0 {
                return Err(super::target_no_match_error(
                    format!(
                        "Policy family at capacity ({POLICY_CAP} rows) — 0 of {} app(s) \
                         limited, {saturated} left unlimited",
                        targets.len()
                    ),
                    &["run 'zelynic u --all' to make room".to_string()],
                ));
            }
            return Err(super::target_no_match_error(
                "No cgroups found for any target — nothing was limited".to_string(),
                &[super::TIP_LIST_APPS.to_string()],
            ));
        }

        // The race-window check (NIGHT-dinner-16): the verdict is
        // verified BEFORE it prints, inside the lock that made it.
        if !crate::ebpf::limiter::Limiter::is_pinned() {
            return Err(anyhow::anyhow!(
                "BPF pins missing after apply — a concurrent operation may have interfered\n  \
                 tip: run 'zelynic recover' to repair state"
            ));
        }
    } // the lock drops here: the probe below runs unserialized

    if saturated > 0 {
        // The partial-saturation warn (improve-30's one-line
        // concise contract): what landed, what did not, and the
        // one command that makes room.
        crate::output::eprintln_warn_labeled(&format!(
            "Policy ceiling saturated: {applied} app(s) limited, {saturated} left \
             unlimited — the policy family's {POLICY_CAP}-row capacity is full; \
             'zelynic u --all' makes room."
        ));
    }

    // NIGHT-hunt-30 (the owner's parity find — "need verify for
    // multi and all strict mode"): the sweep carries the single's
    // self-proving enforcement now. The FIRST applied app is the
    // measured target; the best-effort lane's honesty contract
    // decides the lane's shape:
    //   - saturated == 0: the first app's row landed with the
    //     fresh rate (an already-limited overwrite costs no slot, a
    //     fresh id had room — the warn above did not fire), so the
    //     probe measures a lane that provably carries the rate. An
    //     app that exited between snapshot and write resolves to
    //     nothing at probe time and reads UNVERIFIED, the honest
    //     stand-down — never a guess.
    //   - saturated > 0: NO measurement — a skipped member may be
    //     the very lane the probe would name, and an unlimited path
    //     reads FAILED by its own numbers. The skip note names the
    //     saturated fleet; the warn above already named the fix.
    // --no-test keeps the scripted apply-only shape.
    let probe_outcome = if no_test {
        None
    } else if saturated > 0 {
        crate::output::eprintln_warn_labeled(
            "verify skipped: the sweep saturated — the fleet that landed is not one \
             measurable lane (run 'zelynic status' to see the rows)",
        );
        None
    } else {
        Some(probe::run_enforcement_probe(
            &limiter,
            &targets[0],
            &rates,
            false,
        ))
    };
    // NIGHT-repair-1 ordering (the single's own law): a FAILED probe
    // is the louder, more specific truth — its block names the
    // enforcement failure with the measured numbers attached.
    if let Some(outcome) = &probe_outcome
        && outcome.verdict == probe_report::ProbeVerdict::Failed
    {
        return Err(probe_report::failure_error(&user_apps[0], outcome));
    }
    // The dinner-16 parity at the probe boundary: pins torn down
    // DURING the window are caught here, before any success surface
    // prints (VERIFIED and UNVERIFIED alike).
    if !crate::ebpf::limiter::Limiter::is_pinned() {
        return Err(anyhow::anyhow!(
            "BPF pins missing after the probe — a concurrent operation may have interfered\n  \
             tip: run 'zelynic recover' to repair state"
        ));
    }

    // NIGHT-improve-28: the sweep reverses with the sledgehammer, not
    // a per-target unstrict — the old suggestion built
    // 'zelynic unstrict 3 apps', which is not a target at all.
    // NIGHT-improve-54: the sledgehammer is the --all lane now.
    // The window echo rides the sweep too (night-dragon-fly-1 rev 5):
    // one translated window covers every applied row. W1
    // (night-focus-3): the line was built at the apply instant, back
    // inside the lock block — the epilogue only carries it.
    super::apply_success_epilogue("zelynic u --all", "remove", "", window_line.as_deref());
    if let Some(outcome) = &probe_outcome {
        for line in probe_report::report_lines(outcome) {
            eprintln_safe!("{line}");
        }
    }
    Ok(())
}
