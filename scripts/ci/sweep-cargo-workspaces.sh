#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#
# night-deps-1: the workspace sweep the dependency-maintenance lane
# runs, in one reusable script. night-zen-1 made the weekly refresh
# walk EVERY committed Cargo.toml — the root crate and the detached
# ebpf/, proofs/, fuzz/ packages, plus any manifest a future test or
# audit subfolder adds anywhere under the tree — so a new workspace
# joins the weekly lane without touching the workflow. The walk used
# to live as byte-identical inline copies at two sites (the validate
# job's update step and the commit job's staging step): this script
# is the single source now, the twin-constant drift class closed the
# same way install-bpf-linker.sh closed the installer's.
#
# Discovery law: every Cargo.toml under the repo root whose directory
# is not a target tree (cache-restored build output can never join
# the walk), sorted for stable ordering across machines.
#
# Usage:
#   scripts/ci/sweep-cargo-workspaces.sh               # cargo update in each workspace
#   scripts/ci/sweep-cargo-workspaces.sh --print       # print each manifest path
#   scripts/ci/sweep-cargo-workspaces.sh --print-locks # print each workspace's Cargo.lock path
#   scripts/ci/sweep-cargo-workspaces.sh --check       # sweep nothing; exit 1 if a lock is stale
#
# The --check mode is the local twin of the weekly lane: it prints
# the lockfiles a sweep WOULD move (cargo update --dry-run per
# workspace) and fails when any is behind its registry — the same
# verdict the scheduled job commits, without touching a byte.
#
# night-independent-5 (2026-12-10): the per-workspace freeze. One
# nested workspace carries crates the estate bans at the root but
# that an upstream manifest requires transitively; the sweep must
# never move those rows, because the owner reads the weekly diff to
# see what MOVED and a banned-crate row moving reads as the ban
# leaking (the exact night-independent-5 complaint). The freeze is
# a pin-back, not a skip: the workspace sweeps like every other
# (night-zen-1's freshness law stays intact) and every frozen member
# is then pinned back to the version the COMMITTED lockfile carries
# (`cargo update` has no --exclude flag, so the freeze rides
# --precise; night-independent-5c: the pin target reads
# `git show HEAD:` — the work-tree read pinned to the registry head
# it had just written and the freeze never held). A pin that cannot
# hold (a moved dependency now demands a newer member) fails the
# lane loudly: a frozen row moves only by an owner decision, never
# silently. The advisory nets do not
# weaken: cargo audit (audit.yml, supplychain-verdict.sh --pre)
# still scans every committed lockfile including the frozen rows, so
# an advisory against a frozen crate turns the lane red exactly like
# an unfrozen one. The gate scripts/gates/check-serde-independence.py
# holds the consumer allowlist for the frozen family: any NEW
# consumer fails the push by name.
#
#   ebpf  — serde, serde_json, serde_core, serde_derive: aya-ebpf's
#           own required build-dependency aya-build pulls
#           cargo_metadata -> the serde stack (upstream-structural,
#           build-host-only, never linked into any shipped object;
#           documented in deny.toml and docs/DEPENDENCY_AUDIT.md).
#           Removing it means forking aya-ebpf; the estate chose
#           freeze + guard instead (night-independent-5).

set -euo pipefail

MODE="${1:-sweep}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cd "${REPO_ROOT}"

# The freeze table (night-independent-5): the workspace whose family
# rows never move, and the family itself. Changing either is an
# owner decision recorded in docs/DEPENDENCY_AUDIT.md.
FREEZE_DIR="ebpf"
FREEZE_CRATES="serde serde_json serde_core serde_derive"

is_frozen_dir() {
	[ "${1#./}" = "${FREEZE_DIR}" ]
}

# The version a crate carries in the COMMITTED lockfile at HEAD, or
# empty when the crate or the lockfile is not committed. HEAD is the
# law the sweep must not move: reading the work tree instead reads
# the version the sweep JUST wrote, which turned the first freeze
# round into a permanent no-op — the pin targeted the registry head it
# was meant to undo (night-independent-5c, 2026-12-10, proven
# mechanically: on a mock registry with the family at 1.0.999 while
# HEAD carries 1.0.230/1.0.157, the work-tree read issued
# `--precise 1.0.999` for every family member and moved the lock;
# the committed read pins back to HEAD's rows and the diff holds at
# zero family lines). The zejtron production shape, ported whole.
committed_version() {
	git show "HEAD:$2" 2>/dev/null | sed -n "/^name = \"$1\"\$/{n;s/^version = \"\(.*\)\"\$/\1/p;}"
}

# Pin every frozen family member back to the version the COMMITTED
# lockfile carries (a no-op when the plain sweep did not move it; the
# pin target is HEAD's row, never the swept row — see
# committed_version above). A refused pin is a hard fail: the graph
# now demands a newer member, and that is a CALL OWNER verdict, never
# a silent move.
pin_back_frozen() {
	dir="$1"
	lock="${dir}/Cargo.lock"
	# The word split below iterates a fixed literal from the freeze
	# table above — never user input.
	# shellcheck disable=SC2046
	for crate in ${FREEZE_CRATES}; do
		version="$(committed_version "${crate}" "${lock}")"
		if [ -z "${version}" ]; then
			# Never in the committed lock: nothing to hold — the
			# crate joined the graph this sweep. The serde
			# independence gate owns that verdict by consumer
			# name (check-serde-independence.py).
			echo "FROZEN NOTE: ${crate} is not in the committed ${lock} — new this sweep; the independence gate owns the verdict"
			continue
		fi
		if ! grep -q "^name = \"${crate}\"\$" "${lock}"; then
			echo "FROZEN NOTE: ${crate} left ${lock} this sweep — the upstream passenger chain changed shape" >&2
			continue
		fi
		if (cd "${dir}" && cargo update -p "${crate}" --precise "${version}"); then
			echo "Frozen ${crate} stays at committed ${version} in ${dir}"
		else
			echo "FAIL: the frozen crate ${crate} cannot stay at ${version} in ${dir}" >&2
			echo "FAIL: a moved dependency now requires a newer member — CALL OWNER, never a silent move" >&2
			exit 1
		fi
	done
}

# The walk: sorted, target-tree-free, one manifest per line.
manifests() {
	find . -name Cargo.toml -not -path '*/target/*' | sort
}

case "${MODE}" in
--print)
	manifests | sed 's|^\./||'
	;;
--print-locks)
	manifests | sed 's|^\./||; s|Cargo\.toml$|Cargo.lock|'
	;;
--check)
	stale=0
	while IFS= read -r manifest; do
		dir="$(dirname "${manifest}")"
		if ! pending="$(cd "${dir}" && cargo update --dry-run 2>&1)"; then
			echo "FAIL: cargo update --dry-run failed in ${dir}"
			echo "${pending}"
			stale=1
			continue
		fi
		# Count versioned update rows only ("Updating libc v0.2.1 ->
		# v0.2.2"): the plain 'Updating ' prefix also matches the
		# "Updating crates.io index" progress line the resolver prints
		# even when it locks zero packages, which made every workspace
		# look stale by one on an index refresh (night-independent-5
		# caught the false STALE while proving the freeze).
		updates="$(echo "${pending}" | grep -E 'Updating [A-Za-z0-9_.-]+ v[0-9]' || true)"
		if is_frozen_dir "${dir}"; then
			# The frozen family is invisible to the staleness verdict:
			# the sweep pins it back, so a family row behind the
			# registry is not a stale lock. The wish is still reported
			# (a FROZEN line, never silence — a skipped gate must never
			# look like a passed one).
			moves=0
			if [ -n "${updates}" ]; then
				moves="$(echo "${updates}" | grep -vcE 'Updating (serde|serde_json|serde_core|serde_derive) v' || true)"
			fi
			frozen="$(echo "${updates}" | grep -E 'Updating (serde|serde_json|serde_core|serde_derive) v' || true)"
			if [ -n "${frozen}" ]; then
				echo "FROZEN ${dir}: the frozen family sits behind the registry (the sweep pins it back):"
				awk '{ printf "  %s\n", $0 }' <<<"${frozen}"
			fi
		else
			moves=0
			if [ -n "${updates}" ]; then
				moves="$(echo "${updates}" | grep -vc '^$' || true)"
			fi
		fi
		if [ "${moves}" -gt 0 ]; then
			echo "STALE ${dir}: ${moves} crate(s) behind the registry"
			stale=1
		else
			echo "CURRENT ${dir}"
		fi
	done < <(manifests)
	if [ "${stale}" -ne 0 ]; then
		echo "FAIL: a workspace's lockfile is behind its registry — run the sweep"
		exit 1
	fi
	echo "OK: every committed workspace lockfile is current"
	;;
sweep)
	while IFS= read -r manifest; do
		dir="$(dirname "${manifest}")"
		echo "Refreshing ${dir}"
		(
			cd "${dir}" && cargo update --verbose
		)
		if is_frozen_dir "${dir}"; then
			pin_back_frozen "${dir}"
		fi
	done < <(manifests)
	;;
*)
	echo "usage: $0 [--print | --print-locks | --check]" >&2
	exit 2
	;;
esac
