#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#   (curl + jq are runner staples); not for Windows cmd.exe.
#
# NIGHT-ask-1: the CI gate for tag-triggered workflows
# (crates-io.yml). Ported from the cosmostrix reference's
# scripts/release/wait-for-ci.sh — the same collision class exists
# here: when the owner pushes the release commit and its tag together
# (git push origin main vX.Y.Z), the tag pipeline starts while the
# branch CI (Dragon Guard - CI) is still running on the same SHA —
# without this gate the crates.io publish ships with zero
# serialization, and a crates.io publish is IRREVERSIBLE (a bad
# version can only be yanked, never replaced). This script serializes
# the two: it polls the GitHub Actions API until the ci.yml push-run
# for the exact tagged SHA completes, then requires
# conclusion=success before the caller proceeds.
#
# NIGHT-dinner-1: a second caller now reuses this gate against the
# wholesale workflow — crates-io.yml also waits for the
# gate-keepers.yml push-run on the tagged SHA (WAIT_WORKFLOW_PATH
# override), because the run that actually fails on a stale
# ebpf-prebuilt/ lane is the unfiltered wholesale gate (check 18),
# not ci.yml, whose Rust-surface jobs rebuild the eBPF objects from
# source and therefore build green next to a stale lane. The label
# this script prints derives from the workflow path, so the default
# caller keeps its exact historical log text and the second caller
# gets honest labels.
#
# Semantics:
#   - A ci.yml run for the SHA is queued/in_progress -> keep polling.
#   - The newest completed run must have conclusion=success:
#       success            -> gate PASSES.
#       failure/timed_out/
#       startup_failure    -> classified FIRST (NIGHT-dinner-12, see
#                             below): GitHub-infra failures get up to
#                             WAIT_INFRA_RETRIES automatic re-runs of
#                             the failed jobs; everything else — or a
#                             budget already spent — blocks the publish
#                             (the code the tag points at did not pass
#                             CI).
#       cancelled          -> gate FAILS with a recovery hint. A
#                             cancelled CI never verified the code (the
#                             usual cause: a newer main push cancelled
#                             it via ci.yml's cancel-in-progress). Re-run
#                             CI for the SHA, or re-push the tag.
#   - No ci.yml run exists after the grace period -> gate PASSES:
#       ci.yml runs unfiltered on every push (the Rust-surface
#       `paths:` filter retired in night-dragon-maintenance-2), so a
#       missing run means Actions never registered one at push time,
#       not a filtered-out lane, and there is no run to wait for.
#       The unconditional gate-keepers.yml still covered that push
#       (it runs on EVERY push, unfiltered — see ci.yml's header for
#       the split contract).
#
# NIGHT-dinner-12 — the infra-failure carve-out. GitHub's own
# infrastructure fails sometimes: a release-asset URL answering 500
# mid-download (observed: the shfmt pin step, curl exit 22), a runner
# evicted mid-job, a workflow that never started. A red gate that is
# GitHub's fault must never read as a code fault — and an IRREVERSIBLE
# crates.io publish must not stall on it. When the waited run fails,
# this gate now fetches the failed jobs' logs and hunts for known
# infra signatures (curl 5xx/network classes, runner shutdown,
# download faults). ALL failed jobs signatured -> one re-run of the
# failed jobs is requested (needs permissions: actions: write) and
# polling resumes, up to WAIT_INFRA_RETRIES times. The safety
# property: classification can only BUY A RE-RUN — a real code failure
# fails the re-run too, burns the budget, and blocks exactly as
# before. Logs that cannot be fetched are treated as a real failure
# (never auto-retry what cannot be seen).
#
# Env (all provided by GitHub Actions):
#   GITHUB_API_URL, GITHUB_REPOSITORY, GITHUB_SHA, GITHUB_TOKEN
# Optional overrides:
#   WAIT_TIMEOUT_SECS  (default 1800) total polling budget
#   WAIT_GRACE_SECS    (default  90)  window for a sibling branch-push
#                                      event to register its CI run
#   WAIT_POLL_SECS     (default  30)  poll interval
#   WAIT_WORKFLOW_PATH (default .github/workflows/ci.yml)
#   WAIT_WORKFLOW_LABEL (default: basename of WAIT_WORKFLOW_PATH)
#   WAIT_INFRA_RETRIES (default   2)  automatic re-run budget for
#                                      infra-signatured failures
#
# Usage (from a workflow job carrying permissions: actions: read for
# the wait itself; actions: write additionally unlocks the dinner-12
# automatic re-run of infra-signatured failures):
#   ./scripts/release/wait-for-ci.sh
set -euo pipefail

TIMEOUT_SECS="${WAIT_TIMEOUT_SECS:-1800}"
GRACE_SECS="${WAIT_GRACE_SECS:-90}"
POLL_SECS="${WAIT_POLL_SECS:-30}"
WORKFLOW_PATH="${WAIT_WORKFLOW_PATH:-.github/workflows/ci.yml}"
# NIGHT-dinner-1: every human-facing line below prints this label —
# derived from the path so the default caller's logs stay identical,
# overridden when a caller wants a different display name.
WORKFLOW_LABEL="${WAIT_WORKFLOW_LABEL:-$(basename "${WORKFLOW_PATH}")}"

: "${GITHUB_API_URL:?GITHUB_API_URL is required}"
: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is required}"
: "${GITHUB_SHA:?GITHUB_SHA is required}"
: "${GITHUB_TOKEN:?GITHUB_TOKEN is required}"

deadline=$(($(date +%s) + TIMEOUT_SECS))
grace_until=$(($(date +%s) + GRACE_SECS))
infra_retries_left="${WAIT_INFRA_RETRIES:-2}"
# The re-run request budget's denominator for the attempt counter
# below (the default the left side started from).
WAIT_INFRA_RETRIES_DEFAULTED="${WAIT_INFRA_RETRIES:-2}"
# The run id the last re-run request targeted — re-POSTing for the
# same run while GitHub has not flipped it back to in_progress yet
# would burn the budget twice for one flake.
just_reran=""

# Newest ci.yml push-run for the tagged SHA, or "" when none exists.
# Output: "run_id|status|conclusion|html_url" (conclusion is "-" until
# the run completes; the run id is the dinner-12 re-run target). The
# run list is filtered to event=push + branch=main so
# pull_request-triggered runs of the same SHA never satisfy or fail
# the gate.
newest_run() {
	curl -fsSL \
		-H "Authorization: Bearer ${GITHUB_TOKEN}" \
		-H "Accept: application/vnd.github+json" \
		"${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/actions/runs?event=push&branch=main&head_sha=${GITHUB_SHA}&per_page=50" |
		jq -r '[.workflow_runs[] | select(.path == "'"${WORKFLOW_PATH}"'")]
                        | sort_by(.run_number)
                        | .[-1]
                        | if . == null then "" else "\(.id)|\(.status)|\(.conclusion // "-")|\(.html_url)" end'
}

# Infra signatures (NIGHT-dinner-12): ERE alternation, matched
# case-insensitively against the failed jobs' logs. Every entry is a
# GitHub-side or network-side fault class, never a tree fault: the curl
# transport errors (7 connect, 18 partial file, 22 HTTP >= 400, 26 read
# timeout, 28 operation timeout, 35 TLS, 56 recv, 92 HTTP/2), the 5xx
# response texts, download faults (rustup's component downloads
# included), DNS and route failures, runner eviction, and the apt
# mirror's fetch failures. gate-keepers.sh itself exits only 0 or 1,
# so none of these can be a verdict the tree produced.
INFRA_SIGNATURES='curl: \(7\)|curl: \(18\)|curl: \(22\)|curl: \(26\)|curl: \(28\)|curl: \(35\)|curl: \(56\)|curl: \(92\)|the requested URL returned error: 5|500 Internal Server Error|502 Bad Gateway|503 Service Unavailable|504 Gateway Timeout|failed to download|could not download|download failed for|temporary failure resolving|could not resolve host|network is unreachable|connection reset by peer|connection timed out|operation timed out|the runner has received a shutdown signal|failed to fetch|unable to fetch some archives'

# Classify a completed, non-success run (NIGHT-dinner-12): does EVERY
# failed job carry an infra signature? Echoes the verdict to stdout;
# evidence and reasoning print to stderr so the caller's capture
# stays clean.
#       infra   — every failed job matched a signature, or the run failed
#               with zero failed jobs (startup_failure / runner-level
#               eviction: the failure happened outside any job's tree)
#       real    — at least one failed job shows no infra signature: the
#               tree itself failed; block exactly as before
#       opaque  — a failed job's logs could not be fetched; block (the
#               safe default: never auto-retry what cannot be seen)
classify_failed_run() {
	run_id="$1"
	# NIGHT-hunt-32: a FAILED FETCH is opaque, not infra — the old
	# form read an empty jobs list from a network blip / API error
	# page as "failed with no failed jobs — a startup/runner-level
	# fault" and auto-retried GitHub's side for our-side reasons.
	# Bounded either way by the dinner-12 safety property (a real
	# failure fails the re-run and blocks; never a false PASS).
	jobs_raw="$(curl -fsSL \
		-H "Authorization: Bearer ${GITHUB_TOKEN}" \
		-H "Accept: application/vnd.github+json" \
		"${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/actions/runs/${run_id}/jobs?per_page=100" 2>/dev/null)" || jobs_raw=""
	if [[ -z "${jobs_raw}" ]]; then
		echo "[ci-gate] run ${run_id}: the jobs listing could not be fetched (network/API) — classifying opaque, not infra." >&2
		echo "opaque"
		return
	fi
	if ! jobs="$(jq -r '[.jobs[] | select(.conclusion == "failure" or .conclusion == "timed_out") | .id] | join(" ")' <<<"${jobs_raw}" 2>/dev/null)"; then
		echo "[ci-gate] run ${run_id}: the jobs payload did not parse — classifying opaque, not infra." >&2
		echo "opaque"
		return
	fi
	if [[ -z "${jobs}" ]]; then
		echo "[ci-gate] run ${run_id}: failed with no failed jobs — a startup/runner-level fault (GitHub's side)." >&2
		echo "infra"
		return
	fi
	saw_opaque=0
	for job_id in ${jobs}; do
		log="$(curl -fsSL \
			-H "Authorization: Bearer ${GITHUB_TOKEN}" \
			-H "Accept: application/vnd.github+json" \
			"${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/actions/jobs/${job_id}/logs" 2>/dev/null)" || log=""
		if [[ -z "${log}" ]]; then
			saw_opaque=1
			echo "[ci-gate] failed job ${job_id}: logs unavailable (expired?) — not classifying it as infra." >&2
			continue
		fi
		hits="$(grep -E -i -m 3 "${INFRA_SIGNATURES}" <<<"${log}" || true)"
		if [[ -z "${hits}" ]]; then
			echo "[ci-gate] failed job ${job_id}: no infra signature — the tree itself failed." >&2
			echo "real"
			return
		fi
		echo "[ci-gate] failed job ${job_id}: infra signature evidence:" >&2
		while IFS= read -r hit_line; do
			echo "[ci-gate]   ${hit_line}" >&2
		done <<<"${hits}"
	done
	if [[ "${saw_opaque}" -eq 1 ]]; then
		echo "opaque"
		return
	fi
	echo "infra"
}

# Re-trigger a failed run (NIGHT-dinner-12): the failed jobs only
# when GitHub exposes a failed-jobs set for it, otherwise the whole
# run (a startup_failure has no failed jobs to target). Requires the
# calling job to carry permissions: actions: write.
retrigger_run() {
	run_id="$1"
	if curl -fsSL -X POST \
		-H "Authorization: Bearer ${GITHUB_TOKEN}" \
		-H "Accept: application/vnd.github+json" \
		"${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/actions/runs/${run_id}/rerun-failed-jobs" >/dev/null 2>&1; then
		echo "[ci-gate] re-run requested: failed jobs of run ${run_id}."
		return 0
	fi
	if curl -fsSL -X POST \
		-H "Authorization: Bearer ${GITHUB_TOKEN}" \
		-H "Accept: application/vnd.github+json" \
		"${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}/actions/runs/${run_id}/rerun" >/dev/null 2>&1; then
		echo "[ci-gate] no failed-jobs set to target — re-ran the WHOLE run ${run_id}."
		return 0
	fi
	return 1
}

echo "[ci-gate] workflow: ${WORKFLOW_PATH}"
echo "[ci-gate] sha:      ${GITHUB_SHA}"
echo "[ci-gate] budget:   ${TIMEOUT_SECS}s (grace ${GRACE_SECS}s, poll ${POLL_SECS}s)"

while :; do
	summary="$(newest_run)"
	# NIGHT-dinner-25 regression fix: dinner-12 prepended the run id
	# to newest_run's output for its re-run targeting, which orphaned
	# the `completed|*` prefix test this loop used to branch on — the
	# summary now starts with the numeric run id, so the completed
	# branch was dead code and a green run polled straight into the
	# budget timeout (the rc.3 crates.io gate). The fields are parsed
	# once here; the status FIELD is the branch, never the prefix.
	IFS='|' read -r run_id status conclusion url <<<"${summary}"

	if [[ -z "${summary}" ]]; then
		if (($(date +%s) >= grace_until)); then
			echo "[ci-gate] PASS: no ${WORKFLOW_LABEL} push-run exists for this SHA after the grace period."
			echo "[ci-gate] (${WORKFLOW_LABEL}'s paths filter skipped this commit, or the tag points at a"
			echo "[ci-gate]  commit that predates the workflow — the caller's own direct gates still apply.)"
			exit 0
		fi
		echo "[ci-gate] no ${WORKFLOW_LABEL} run visible yet (commit+tag pushed together?); polling..."
	elif [[ "${status}" == "completed" ]]; then
		if [[ "${conclusion}" == "success" ]]; then
			echo "[ci-gate] PASS: ${WORKFLOW_LABEL} completed with conclusion=success."
			echo "[ci-gate] run: ${url}"
			exit 0
		fi
		# NIGHT-dinner-12: before blocking an IRREVERSIBLE publish on
		# a red run, ask WHY it is red (see the header). Infra verdicts
		# buy automatic re-runs of the failed jobs; real / opaque
		# verdicts — and a spent budget — block exactly as before.
		verdict="$(classify_failed_run "${run_id}")"
		if [[ "${verdict}" == "infra" ]]; then
			if [[ "${just_reran}" == "${run_id}" ]]; then
				echo "[ci-gate] re-run of run ${run_id} requested; GitHub has not flipped it back yet — polling..."
			elif [[ "${infra_retries_left}" -gt 0 ]]; then
				infra_retries_left=$((infra_retries_left - 1))
				attempt=$((WAIT_INFRA_RETRIES_DEFAULTED - infra_retries_left))
				echo "::warning::${WORKFLOW_LABEL} concluded '${conclusion}' with GitHub-infra signatures — automatic re-run ${attempt}/${WAIT_INFRA_RETRIES_DEFAULTED}."
				if ! retrigger_run "${run_id}"; then
					echo "::error::the re-run request itself failed (does this job carry permissions: actions: write?)."
					echo "::error::Blocking as a hard failure — the tree may be fine; re-run this gate job after fixing the token."
					echo "::error::run: ${url}"
					exit 1
				fi
				just_reran="${run_id}"
				sleep "${POLL_SECS}"
				continue
			else
				echo "::error::${WORKFLOW_LABEL} kept failing with GitHub-infra signatures after ${WAIT_INFRA_RETRIES_DEFAULTED} automatic re-run(s) —"
				echo "::error::GitHub's side is failing right now, not the code. Re-run this gate job later, or re-push the tag once it recovers."
				echo "::error::run: ${url}"
				exit 1
			fi
		fi
		echo "::error::${WORKFLOW_LABEL} concluded '${conclusion}' for the tagged SHA — the publish pipeline is blocked."
		echo "::error::run: ${url}"
		if [[ "${conclusion}" == "cancelled" ]]; then
			echo "::error::A cancelled CI never verified this code (a newer main push likely"
			echo "::error::cancelled it via ci.yml's cancel-in-progress). Re-run CI for the SHA"
			echo "::error::(Actions UI or: gh run rerun <run-id>), then re-run this gate job —"
			echo "::error::or re-push the tag."
		fi
		exit 1
	else
		echo "[ci-gate] ${WORKFLOW_LABEL} run is ${status} (conclusion so far: ${conclusion}); waiting ${POLL_SECS}s..."
	fi

	if (($(date +%s) + POLL_SECS > deadline)); then
		echo "::error::ci-gate timed out after ${TIMEOUT_SECS}s waiting for ${WORKFLOW_LABEL} on ${GITHUB_SHA}."
		echo "::error::Re-run this gate job once CI finishes, or push the tag again."
		exit 1
	fi
	sleep "${POLL_SECS}"
done
