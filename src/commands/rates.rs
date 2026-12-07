// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! CLI rate-string resolution — positional rate vs per-direction flags.

use anyhow::{Result, bail};

// NIGHT-hunt-Z9: the shadowed-positional pins live under the single
// test/ tree (cosmostrix Pattern C), #[path]-wired exactly like the
// ux and argv pin families.
#[cfg(all(test, feature = "ebpf"))]
#[path = "../../test/cli/rates_shadow_tests.rs"]
mod rates_shadow_tests;

// ── The override's silence (NIGHT-improve-30) ─────────────────────────
//
// The former `--allow-dangerous` path printed up to three "[limiter]
// WARNING: rate below minimum — overriding with --allow-dangerous"
// lines per invocation. That was request-echo noise by the
// NIGHT-improve-28 standard: the user typed the override themselves,
// the shell history carries it, and re-reading their own flag name
// back to them three times is the exact verbosity this task retires.
// The unified `--force-this` flag therefore overrides the bounds
// SILENTLY — the flag is the acknowledgment; the enforced rate is
// visible in 'zelynic status' for the verification.

/// Parse a rate string with validation.
///
/// The zero refusal (the night-peak-lts review's FIX-2 find): the
/// parser accepts `0` and `validate_rate` deliberately lets it pass
/// (the BPF schema's BLOCK verdict, which the `block` verb owns),
/// so `zelynic s brave 0kb` used to apply a silent full block under
/// the LIMIT verb — the docs' own `1kb` minimum never reached it.
/// On the strict surface zero is refused with the pointer to the
/// verb that owns the intent; `--force-this` stays the documented
/// "yes, really zero" escape hatch (rate 0 through the limit lane
/// is a legitimate shape the block verb itself writes).
#[cfg(feature = "ebpf")]
fn parse_rate_checked(s: &str, force_this: bool) -> Result<u64> {
    use crate::ebpf::limiter::{parse_rate, validate_rate};
    let rate = parse_rate(s)?;
    if !force_this {
        if rate == 0 {
            bail!(
                "rate must be at least 1kb (1000 B/s). \
                 To block traffic entirely, use 'zelynic block <target>'."
            );
        }
        validate_rate(rate)?;
    }
    Ok(rate)
}

/// Resolve rates from CLI args. Priority: -d/-u flags > positional rate.
///
/// If -d or -u is specified, use those (per-direction).
/// If neither -d nor -u, but positional rate exists, use it for BOTH directions.
/// If nothing specified, return empty RateSpec (caller should error).
///
/// NIGHT-hunt-Z9 (the shadowed-positional honesty note): when a
/// positional rate rides beside -d/-u, the priority rule used to
/// drop it WITHOUT A WORD — and without parsing it, so
/// `zelynic s brave not-a-rate -d 100kb` sailed past the input
/// boundary with its typo unexamined, violating the
/// parse-before-execute ladder every handler here documents (a
/// typo'd rate must surface its did-you-mean tip before the root
/// ask). The shadowed positional is now PARSED (a garbage value
/// errors with its tip; the value itself still applies nowhere) and
/// a valid one prints the ignored-input note — the same stderr-only
/// honesty contract `--print-json`, `--interval`, and `--focus`
/// already carry: stdout and exit codes untouched, scripts
/// unaffected, the human learns why the typed number did not land.
#[cfg(feature = "ebpf")]
pub(crate) fn resolve_rates(
    rate: Option<&str>,
    download: Option<&str>,
    upload: Option<&str>,
    force_this: bool,
) -> Result<crate::ebpf::limiter::RateSpec> {
    if download.is_some() || upload.is_some() {
        // -d or -u specified → per-direction wins; a positional rate
        // beside it is shadowed, never silently dropped (see the
        // module note above — parse it, then name the shadow).
        if let Some(r) = rate {
            use crate::ebpf::limiter::parse_rate;
            parse_rate(r)?; // parse only: the shadowed value applies
            // nowhere, so the 1kb floor is not its
            // question — a typo is (the tip ladder).
            crate::output::eprintln_warn_labeled(&format!(
                "positional rate '{r}' ignored — -d/-u options take priority \
                 (pass -d and -u together for both directions)"
            ));
        }
        parse_rates(download, upload, force_this)
    } else if let Some(r) = rate {
        // No -d/-u, but positional rate → both = rate.
        let r_bps = parse_rate_checked(r, force_this)?;
        Ok(crate::ebpf::limiter::RateSpec {
            download: Some(r_bps),
            upload: Some(r_bps),
        })
    } else {
        // Nothing specified.
        Ok(crate::ebpf::limiter::RateSpec {
            download: None,
            upload: None,
        })
    }
}

// ━━ Helpers ━━

#[cfg(feature = "ebpf")]
fn parse_rates(
    download: Option<&str>,
    upload: Option<&str>,
    force_this: bool,
) -> Result<crate::ebpf::limiter::RateSpec> {
    use crate::ebpf::limiter::{parse_rate, validate_rate};

    let dl = match download {
        Some(s) => {
            let rate = parse_rate(s)?;
            if !force_this {
                if rate == 0 {
                    bail!(
                        "rate must be at least 1kb (1000 B/s). \
                         To block traffic entirely, use 'zelynic block <target>'."
                    );
                }
                validate_rate(rate)?;
            }
            Some(rate)
        }
        None => None,
    };

    let ul = match upload {
        Some(s) => {
            let rate = parse_rate(s)?;
            if !force_this {
                if rate == 0 {
                    bail!(
                        "rate must be at least 1kb (1000 B/s). \
                         To block traffic entirely, use 'zelynic block <target>'."
                    );
                }
                validate_rate(rate)?;
            }
            Some(rate)
        }
        None => None,
    };

    Ok(crate::ebpf::limiter::RateSpec {
        download: dl,
        upload: ul,
    })
}
