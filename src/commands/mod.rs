// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Command handlers for zelynic CLI (the cosmic dragon architecture — pure eBPF).

#[cfg(feature = "ebpf")]
pub(crate) mod block;
// The safety blocklist is pure data (no eBPF dependency) — always
// compiled so --help can count it in every build. The rate and
// strict handler modules are eBPF-only surfaces.
#[cfg(feature = "ebpf")]
pub(crate) mod cleanup;
#[cfg(feature = "ebpf")]
pub(crate) mod eagle;
#[cfg(feature = "ebpf")]
pub(crate) mod eagle_focus;
pub(crate) mod guarantee;
pub(crate) mod help;
// NIGHT-hunt-39: the flag estate (Global options, Rate formats, Pro
// mode) split from help.rs at the 600-line no-mercy cap — every
// spelling surface one module, the flag_row tier law included.
// Pure reference rendering (no eBPF dependency), like help.
pub(crate) mod help_flags;
// The help verb's topic door (S-H5's nearest-repair engine included)
// split from help.rs at the 600-line no-mercy cap — a pure move, the
// shapes byte-for-byte what help.rs carried.
pub(crate) mod help_topic;
#[cfg(feature = "ebpf")]
pub(crate) mod list_apps;
#[cfg(feature = "ebpf")]
pub(crate) mod monitor;
#[cfg(feature = "ebpf")]
pub(crate) mod probe;
#[cfg(feature = "ebpf")]
pub(crate) mod probe_report;
#[cfg(feature = "ebpf")]
pub(crate) mod probe_role;
#[cfg(feature = "ebpf")]
pub(crate) mod rates;
// NIGHT-dinner-11: recover split from cleanup (the LOC-cap push —
// crash repair is a different concern from user-initiated removal).
#[cfg(feature = "ebpf")]
pub(crate) mod recover;
pub(crate) mod safety;
// night-total-hardening-1: the id-door split rides the ebpf gate
// with its parent family — its fns are all cfg(ebpf), so the
// module declaration and safety.rs's re-export must gate too, or
// the dormant flavor (Miri's, check-all's no-default-features
// leg) fails E0432 on names that do not exist there.
#[cfg(feature = "ebpf")]
pub(crate) mod safety_id;
// NIGHT-improve-53: the masterclass '::' list grammar — the
// routing law (target_is_list) and the list validation the unified
// verbs (strict / block / unstrict) share. Split from safety.rs at
// the 600-line cap, the same one-theme-one-file discipline that
// gave strict_all.rs and dispatch_common.rs their own homes.
#[cfg(feature = "ebpf")]
pub(crate) mod strict;
#[cfg(feature = "ebpf")]
pub(crate) mod target_grammar;
// night-during's LOC-cap split: the strict-all handler moved out of
// strict.rs when the --during threading crossed the 500-line cap.
// night-signature-advanced-1: UNGATED on purpose — the provenance
// report is not an eBPF surface; a dormant build carries the same
// masked identity and answers `sig` the same way (the original
// cfg gate above belonged to strict_all and is restored there).
pub(crate) mod sig_commit_sig;
pub(crate) mod sig_report;
#[cfg(feature = "ebpf")]
pub(crate) mod strict_all;

#[cfg(not(feature = "ebpf"))]
use anyhow::Result;
#[cfg(feature = "ebpf")]
use anyhow::Result;

use crate::cli::{Cli, Commands};

// NIGHT-improve-44: the 600-line cap split — the dispatch-shared
// surfaces (apply epilogue, root gate, no-match hard error, dormant
// refusal, unpin cleanup) live in dispatch_common.rs, re-exported
// here so every super:: call site and arm resolves identically.
mod dispatch_common;
// The moved items carry their own lane gates (ebpf for the live
// surfaces, not(ebpf) for the dormant refusal) — the re-exports
// wear the same gates so both lanes resolve exactly as the
// pre-split file did.
#[cfg(not(feature = "ebpf"))]
pub(crate) use dispatch_common::ebpf_disabled;
#[cfg(feature = "ebpf")]
pub(crate) use dispatch_common::{
    TIP_LIST_APPS, TIP_STATUS, apply_success_epilogue, ensure_root, target_no_match_error,
    unpin_all_bpf,
};

/// Top-level CLI dispatch.
pub(crate) fn dispatch(cli: Cli) -> Result<()> {
    // NIGHT-boost-24: --print-json riding a non-JSON surface is a
    // silent no-op no more — one stderr note names the flag's scope
    // (the armed error door + the JSON report list). Dispatch-level,
    // so every arm (including the no-subcommand help fallback) is
    // covered exactly once; the JSON surfaces themselves pass the
    // gate silently.
    if cli.print_json && !crate::cli::command_honors_print_json(cli.command.as_ref()) {
        crate::cli::warn_print_json_scope();
    }
    match cli.command {
        // NIGHT-improve-53 (the masterclass unification) +
        // NIGHT-improve-54 (the sweep merge): strict / block /
        // unstrict are ONE verb per family, and --all is the sweep
        // LANE of each — the target grammar (target_grammar) picks
        // the single/list lane, this dispatch picks target-vs-fleet.
        // The three retired -all spellings (strict-all/sa,
        // block-all/ba, unstrict-all/ua) land on the ux redirect
        // table's successor tips.
        Some(Commands::Strict {
            target,
            rate,
            download,
            upload,
            all,
            force_this,
            no_test,
            per_socket,
            floor,
            ceil,
            floor_download,
            floor_upload,
            ceil_download,
            ceil_upload,
            during,
        }) => {
            #[cfg(feature = "ebpf")]
            {
                // NIGHT-improve-54: the sweep lane. On --all the
                // TARGET positional is absent by grammar, so clap
                // parks a lone positional in its slot — `s --all
                // 500kb` carries the RATE there. Reinterpreted here
                // (the CLI boundary owns the shape), with the
                // two-positional shape refused: a target beside
                // --all is a lane confusion, whatever the values.
                if all {
                    // night-cafe-1 (F12): the sweep refuses --per-socket
                    // at the routing rung — the flag rode this arm
                    // NOWHERE before (handle_strict_all never carried
                    // the param, the probe hard-coded the group shape),
                    // so `s --all 500kb --per-socket` under root
                    // enforced fleet-wide GROUP rows while the flag sat
                    // silent: a no-op, the class the estate's own law
                    // forbids ("never a silent no-op"). The list lane
                    // refuses the same combination with a tip (D65's
                    // routing law); the sweep rides the same law and
                    // the same voice — one per-app group row is the
                    // sweep's shape, the per-connection multiplication
                    // is the single-target lane's.
                    if per_socket {
                        return Err(anyhow::anyhow!(
                            "--per-socket is the single-target lane — the sweep writes one \
                             group row per app\n  \
                             tip: limit the one server app alone: zelynic s <app> <rate> \
                             --per-socket"
                        ));
                    }
                    if let (Some(stray), Some(_)) = (target.as_deref(), rate.as_deref()) {
                        return Err(anyhow::anyhow!(
                            "--all sweeps every user app — it takes a rate, not a target\n  \
                             tip: zelynic s --all 500kb (drop '{stray}', or drop --all)"
                        ));
                    }
                    let sweep_rate = rate.as_deref().or(target.as_deref());
                    return strict_all::handle_strict_all(
                        sweep_rate,
                        download.as_deref(),
                        upload.as_deref(),
                        force_this,
                        no_test,
                        guarantee::BracketFlags {
                            floor: floor.as_deref(),
                            ceil: ceil.as_deref(),
                            floor_download: floor_download.as_deref(),
                            floor_upload: floor_upload.as_deref(),
                            ceil_download: ceil_download.as_deref(),
                            ceil_upload: ceil_upload.as_deref(),
                        },
                        during.as_deref(),
                    );
                }
                match target.as_deref() {
                    Some(t) => {
                        strict::handle_strict(
                            t,
                            rate.as_deref(),
                            download.as_deref(),
                            upload.as_deref(),
                            force_this,
                            no_test,
                            per_socket,
                            // improve-40-b: the six bracket flags ride one
                            // struct (the per-direction spellings included).
                            guarantee::BracketFlags {
                                floor: floor.as_deref(),
                                ceil: ceil.as_deref(),
                                floor_download: floor_download.as_deref(),
                                floor_upload: floor_upload.as_deref(),
                                ceil_download: ceil_download.as_deref(),
                                ceil_upload: ceil_upload.as_deref(),
                            },
                            during.as_deref(),
                        )
                    }
                    // clap's required_unless_present owns this rung;
                    // the crafted fallback is the no-panic posture
                    // if that attribute ever drifts.
                    None => Err(anyhow::anyhow!(
                        "a target is required unless --all sweeps the fleet\n  \
                         tip: zelynic s brave 100kb, or zelynic s --all 500kb"
                    )),
                }
            }
            #[cfg(not(feature = "ebpf"))]
            {
                // per_socket joins the tuple with the other payload
                // fields: the dormant-mode build destructures every
                // strict flag here so -D warnings never sees an
                // unused binding (the CI build leg's -D warnings ride
                // the no-default-features leg; the field is read only
                // on the ebpf side, so the dormant arm silences it).
                let _ = (
                    target,
                    rate,
                    download,
                    upload,
                    all,
                    force_this,
                    no_test,
                    per_socket,
                    floor,
                    ceil,
                    floor_download,
                    floor_upload,
                    ceil_download,
                    ceil_upload,
                    during,
                );
                ebpf_disabled()
            }
        }

        Some(Commands::Block {
            target,
            all,
            force_this,
            during,
        }) => {
            #[cfg(feature = "ebpf")]
            {
                // NIGHT-improve-54: the block sweep lane (the former
                // block-all verb) — it takes no target at all.
                if all {
                    if let Some(stray) = target.as_deref() {
                        return Err(anyhow::anyhow!(
                            "--all blocks every user app — it takes no target\n  \
                             tip: zelynic b --all (drop '{stray}', or drop --all)"
                        ));
                    }
                    return block::handle_block_all(force_this, during.as_deref());
                }
                match target.as_deref() {
                    Some(t) => block::handle_block(t, force_this, during.as_deref()),
                    None => Err(anyhow::anyhow!(
                        "a target is required unless --all sweeps the fleet\n  \
                         tip: zelynic b brave, or zelynic b --all"
                    )),
                }
            }
            #[cfg(not(feature = "ebpf"))]
            {
                let _ = (target, all, force_this, during);
                ebpf_disabled()
            }
        }

        // NIGHT-improve-53: unstrict's '::' routing lives inside
        // cleanup::handle_unstrict (the masterclass router).
        // NIGHT-improve-54: --all is the emergency-reset lane (the
        // former unstrict-all verb) — it takes no target at all.
        Some(Commands::Unstrict { target, all }) => {
            #[cfg(feature = "ebpf")]
            {
                if all {
                    if let Some(stray) = target.as_deref() {
                        return Err(anyhow::anyhow!(
                            "--all removes every limit on the machine — it takes no target\n  \
                             tip: zelynic u --all (drop '{stray}', or drop --all)"
                        ));
                    }
                    return cleanup::handle_unstrict_all();
                }
                match target.as_deref() {
                    Some(t) => cleanup::handle_unstrict(t),
                    None => Err(anyhow::anyhow!(
                        "a target is required unless --all resets the fleet\n  \
                         tip: zelynic u brave, or zelynic u --all"
                    )),
                }
            }
            #[cfg(not(feature = "ebpf"))]
            {
                let _ = (target, all);
                ebpf_disabled()
            }
        }

        Some(Commands::Recover) => {
            #[cfg(feature = "ebpf")]
            {
                recover::handle_recover()
            }
            #[cfg(not(feature = "ebpf"))]
            {
                ebpf_disabled()
            }
        }

        // night-focus-2 (P6-a): the help verb — the reference bare,
        // one verb's door with a topic, the usage-class block for an
        // unknown one (exit 2). The --print-json honesty note already
        // rode at the dispatch gate above (help is not a JSON
        // surface).
        Some(Commands::Help { topic }) => {
            crate::commands::help_topic::handle_topic(topic.as_deref())
        }

        Some(Commands::Status) => {
            #[cfg(feature = "ebpf")]
            {
                monitor::handle_status(cli.print_json)
            }
            #[cfg(not(feature = "ebpf"))]
            {
                ebpf_disabled()
            }
        }

        Some(Commands::ListApps) => {
            #[cfg(feature = "ebpf")]
            {
                list_apps::handle_list_apps(cli.print_json)
            }
            #[cfg(not(feature = "ebpf"))]
            {
                ebpf_disabled()
            }
        }

        Some(Commands::EagleEyes {
            targets,
            interval,
            focus,
            depth,
            deep,
        }) => {
            #[cfg(feature = "ebpf")]
            {
                if depth {
                    // The one-shot mode has no refresh loop: the
                    // live-only cadence flag answers with the same
                    // honesty the --print-json scope-note carries —
                    // one stderr line, stdout and exit codes
                    // untouched (NIGHT-master-1). night-ux-1 (the
                    // owner's 200kb-on-Brave session): the note names
                    // the flag that DOES control the one-shot run's
                    // window and what that window IS (the measurement
                    // span), so the reader lands on the working
                    // answer instead of a dead end.
                    if interval.is_some() {
                        eprintln_safe!(
                            "{}",
                            crate::output::warn_bold(
                                "--interval ignored (--depth prints one report and exits; use --focus <SEC> to widen the measurement window)"
                            )
                        );
                    }
                    // night-netrunner-4: --deep names the LIVE
                    // monitor's figure family; the one-shot report
                    // already IS the deep surface (its whole job), so
                    // the flag answers with the same ignored-note
                    // honesty instead of silently double-meaning.
                    if deep {
                        eprintln_safe!(
                            "{}",
                            crate::output::warn_bold(
                                "--deep ignored (--depth's report already carries the deep figures)"
                            )
                        );
                    }
                    eagle::handle_eagle_eyes_depth(
                        targets.as_deref(),
                        focus.as_deref(),
                        cli.print_json,
                    )
                } else {
                    // NIGHT-private-research-3: the mirror image of
                    // the --interval note above — --focus is the
                    // one-shot report's traffic window, and the live
                    // monitor needs no window (its frames ARE one).
                    // One stderr note, stdout and exit codes
                    // untouched (the ignored-note contract).
                    //
                    // night-dragon-fly-1: the grammar check rides
                    // FIRST — the owner's D73/D74 find walked
                    // `--focus 0s` and `--focus 31s` through the
                    // ignored-note as if they were valid windows.
                    // The --interval law is the mirror: an
                    // out-of-grammar value is a hard error (exit 1,
                    // the same bounds sentence the --depth lane
                    // answers with), while an in-grammar value keeps
                    // the note and untouched stdout. A typo is never
                    // silently absorbed — the tool refuses what it
                    // would never honor anywhere else.
                    if let Some(window) = focus.as_deref() {
                        crate::ebpf::limiter::parse_focus_window(window)?;
                        eprintln_safe!(
                            "{}",
                            crate::output::warn_bold(
                                "--focus ignored (the live monitor is already continuous — it owns --depth's traffic-window job)"
                            )
                        );
                    }
                    monitor::handle_eagle_eyes(targets.as_deref(), interval.as_deref(), deep)
                }
            }
            #[cfg(not(feature = "ebpf"))]
            {
                let _ = (targets, interval, focus, depth, deep);
                ebpf_disabled()
            }
        }

        Some(Commands::Doctor) => crate::capabilities::run_doctor(cli.print_json),
        // night-signature-advanced-1: the six-depth provenance
        // report (subcommand only, no --sig spelling — the owner's
        // call; the D4 object-integrity row is night-depth-hardening-Z2,
        // the D5 commit-signature row is night-solid-defense-2).
        // Exits 1 itself on a tampered verdict.
        Some(Commands::Sig) => {
            // Prints the ladder itself and exits 1 on a tampered
            // verdict; on Authentic it returns and the Ok(()) keeps
            // the dispatcher's Result shape.
            sig_report::run();
            Ok(())
        }

        // NIGHT-upgrade-charger-core-1-b: the enforcement probe's hidden child
        // roles — spawned by the probe orchestrator, never typed by hand.
        #[cfg(feature = "ebpf")]
        Some(Commands::ProbeServer { port, mode }) => probe_role::run_server_role(port, &mode),
        #[cfg(not(feature = "ebpf"))]
        Some(Commands::ProbeServer { .. }) => ebpf_disabled(),
        #[cfg(feature = "ebpf")]
        Some(Commands::ProbeClient { addr, mode, secs }) => {
            probe_role::run_client_role(&addr, &mode, secs)
        }
        #[cfg(not(feature = "ebpf"))]
        Some(Commands::ProbeClient { .. }) => ebpf_disabled(),

        None => {
            // No subcommand: print the end-to-end reference — the same
            // single help surface as `zelynic --help`, written through
            // the broken-pipe-safe stdout path (exit 0).
            help::print_help();
            Ok(())
        }
    }
}
