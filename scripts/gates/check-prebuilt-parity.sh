#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#
# ZELYNIC PREBUILT eBPF PARITY CHECK (NIGHT-ask-2, refreshed by
# night-dragon-maintenance-0 — the digest algorithm is blake3,
# upgraded from sha256)
#
# Guards the ebpf-prebuilt/ lane — the two maintainer-built objects
# that make `cargo install zelynic` land the full-featured binary on
# a plain stable toolchain (cargo's package walk cannot carry the
# detached ebpf/ workspace, so the registry tarball ships these
# objects instead; provenance: ebpf-prebuilt/manifest.toml).
#
# What is checked, and why each row is load-bearing:
#   1. Both objects exist and are structurally sane ELFs (magic +
#      minimum size). A missing or truncated object would make the
#      registry lane's build.rs panic on every `cargo install`.
#   2. Every manifest [[object]] row matches the file on disk
#      (blake3 + size). A tampered or partially refreshed directory
#      fails here instead of shipping an unaccounted artifact.
#   3. The manifest's ebpf_tree_blake3 equals the blake3 over the
#      byte-order-sorted git-tracked ebpf/ file hashes — the
#      STALENESS guard: any change under ebpf/ (sources, locks,
#      pins, target spec) changes the tree hash, and the gate fails
#      until scripts/release/refresh-prebuilt.sh regenerates the
#      lane. The shipped objects can never silently fall behind the
#      sources they claim to carry.
#   4. No tracked file under ebpf/ hides behind an assume-unchanged
#      or skip-worktree flag — the PHANTOM-PIN guard (NIGHT-repair-1):
#      the tree hash in row 3 reads on-disk content, so a hidden
#      file's local churn hashes into the pin while the commit stages
#      the old bytes; the pin then passes locally and fails CI's
#      clean checkout (the 2523b7d shape). The commit gate runs this
#      row, so a phantom pin is refused at the source, not in CI.
#
# Deliberately NOT checked: a rebuild-and-byte-compare of the
# objects. bpf-linker 0.11.1 under the dated pin reproduced both
# objects byte-identically on 2026-09-27 (forced-rebuild evidence in
# refresh-prebuilt.sh's header), but byte reproducibility is a host
# property, not a contract — the tree-hash pin is deterministic on
# every Linux and is the enforcement surface. The same discipline as
# check-release-parity.sh: pin what is deterministic, document what
# is not.
#
# The manifest is generator-controlled (refresh-prebuilt.sh — the ONE
# WRITER of the lane — writes a flat-key header plus one [[object]]
# block per object), so parsing is deliberately simple awk over that
# exact shape. The digest tool is the reference b3sum binary
# (crates.io b3sum, installed at the pinned version by
# scripts/dev/bootstrap-ebpf.sh); build/blake3.rs is the reader-side
# implementation and the standalone build suite pins the two to the
# same vectors.
#
# Usage: bash scripts/gates/check-prebuilt-parity.sh
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

# The install locations are not on PATH in every invocation context
# (the pre-commit hook runs non-login shells): the bootstrap installs
# b3sum into ~/.cargo/bin, so prepend the known homes before probing.
for bin_dir in "${HOME}/.cargo/bin" "${HOME}/.local/bin"; do
	[ -d "${bin_dir}" ] && PATH="${bin_dir}:${PATH}"
done
export PATH

PREBUILT_DIR="ebpf-prebuilt"
MANIFEST="${PREBUILT_DIR}/manifest.toml"
FAILED=0

# The digest tool probe (fail closed, the fix named): every pin this
# gate recomputes is a blake3, so without the reference b3sum the
# verdict cannot even exist.
if ! b3sum --version >/dev/null 2>&1; then
	echo "FAIL: the digest tool b3sum is not on PATH — the prebuilt lane's pins are blake3 (night-dragon-maintenance-0)." >&2
	echo "      One command: ./scripts/dev/bootstrap-ebpf.sh (installs the toolchain pair plus the pinned b3sum)" >&2
	exit 1
fi

fail() {
	echo "FAIL: $*"
	FAILED=$((FAILED + 1))
}

pass() {
	echo "PASS: $*"
}

# blake3 over the byte-order-sorted git-tracked ebpf/ file hashes.
# The LC_ALL=C pin is load-bearing (the NIGHT-hunt-Z6 find, the
# 779907d shape): a bare `sort -z` follows the invoking shell's
# collation, and a UTF-8 desktop locale reorders the very list a C
# locale sorts by raw bytes ("ebpf/bpfel-unknown-none.json" before
# "ebpf/Cargo.lock" — punctuation ignored, case folded; "Cargo"
# first under byte order) — so one identical ebpf/ tree, clean
# `git status` on both sides, hashed to two different pins: the
# maintainer's host passed every local gate against a manifest CI's
# clean checkout refused on this row alone. LC_ALL=C makes the pin
# deterministic on every Linux, the property this header always
# claimed. The hashed listing carries each file's path, so a
# content-preserving rename under ebpf/ still stales the pin (the
# pin describes the tree, not just its content multiset), and the
# NUL-separated -z pipeline is locale-proof and newline-proof by
# construction. Kept in lockstep with scripts/release/refresh-prebuilt.sh
# (which ends every generation by running THIS gate, so the two
# implementations cannot drift apart silently).
ebpf_tree_blake3() {
	git ls-files -z -- ebpf/ |
		LC_ALL=C sort -z |
		xargs -0 -r b3sum |
		b3sum |
		awk '{print $1}'
}

# ── 1. the lane exists and its objects are structurally sane ──────
if [ ! -d "$PREBUILT_DIR" ]; then
	fail "ebpf-prebuilt/ is missing — the registry lane cannot ship. Run ./scripts/release/refresh-prebuilt.sh"
	echo "FAIL: 1 of 3 checks (lane missing)"
	exit 1
fi
if [ ! -f "$MANIFEST" ]; then
	fail "ebpf-prebuilt/manifest.toml is missing — regenerate with ./scripts/release/refresh-prebuilt.sh"
	FAILED=$((FAILED + 1))
else
	pass "manifest present (${MANIFEST})"
fi

for name in zelynic-observer zelynic-limiter; do
	file="${PREBUILT_DIR}/${name}.o"
	if [ ! -f "$file" ]; then
		fail "${file} is missing — regenerate with ./scripts/release/refresh-prebuilt.sh"
		continue
	fi
	magic="$(head -c 4 "$file" | od -An -tx1 | tr -d ' \n')"
	if [ "$magic" != "7f454c46" ]; then
		fail "${file} is not an ELF file (magic ${magic})"
		continue
	fi
	size="$(stat -c%s "$file")"
	if [ "$size" -lt 64 ]; then
		fail "${file} is only ${size} bytes — too short for an ELF64 header"
		continue
	fi
	pass "${name} is a structurally sane ELF (${size} bytes)"
	# The RELOCATABLE-SYMBOL guard (NIGHT-repair-4): aya's loader
	# resolves map relocations and in-section function relocations;
	# any GLOBAL UNDEFINED FUNC symbol it must instead refuse with
	# "function 0xADDR not found while relocating <prog>" at LOAD
	# time — on the CI VMs, the only place the object ever loads.
	# The find that bought this row: u64::saturating_mul lowers to
	# the 128-bit __multi3 compiler-rt libcall on the BPF target
	# (the ISA has no 128-bit multiply), bpf-linker emits it as an
	# unresolved relocation, cargo build stays green, and every
	# apply on every leg dies at once ("Failed to load BPF object").
	# A plain `readelf -s` over the shipped object catches the class
	# BEFORE the push: the null symbol (index 0) and pure-NOTYPE
	# locals are the ELF spec's own furniture; a GLOBAL UNDEFINED
	# symbol is a call the loader cannot make.
	undef_globals="$(readelf -sW "$file" 2>/dev/null |
		awk '$7 == "UND" && $5 == "GLOBAL" {print $8}' |
		grep -v '^$' || true)"
	if [ -n "$undef_globals" ]; then
		fail "${name} carries undefined GLOBAL symbols the aya loader cannot relocate: ${undef_globals}"
	else
		pass "${name} has no undefined GLOBAL symbols (the loader's relocation surface is closed)"
	fi
done

# ── 2. every manifest row matches the file on disk ───────────────
if [ -f "$MANIFEST" ]; then
	# One line per [[object]] block: "name blake3 size"
	while read -r name want_sha want_size; do
		[ -n "$name" ] || continue
		file="${PREBUILT_DIR}/${name}.o"
		if [ ! -f "$file" ]; then
			fail "manifest names ${name} but the file is absent"
			continue
		fi
		got_sha="$(b3sum "$file" | awk '{print $1}')"
		got_size="$(stat -c%s "$file")"
		if [ "$got_sha" != "$want_sha" ]; then
			fail "${name} blake3 drift: manifest ${want_sha}, disk ${got_sha}"
		elif [ "$got_size" != "$want_size" ]; then
			fail "${name} size drift: manifest ${want_size}, disk ${got_size}"
		else
			pass "${name} matches its manifest row (blake3 + size)"
		fi
	done < <(
		awk '
                        /^\[\[object\]\]/ {
                                if (name != "") print name, sha, size
                                name = ""; sha = ""; size = ""
                        }
                        /^name = / { gsub(/"/, "", $3); name = $3 }
                        /^blake3 = / { gsub(/"/, "", $3); sha = $3 }
                        /^size = / { size = $3 }
                        END { if (name != "") print name, sha, size }
                ' "$MANIFEST"
	)

	# ── 3. the manifest's tree pin equals the live ebpf/ tree ──────
	want_tree="$(awk -F'"' '/^ebpf_tree_blake3 = /{print $2}' "$MANIFEST")"
	got_tree="$(ebpf_tree_blake3)"
	if [ -z "$want_tree" ]; then
		fail "manifest carries no ebpf_tree_blake3 — regenerate with ./scripts/release/refresh-prebuilt.sh"
	elif [ "$want_tree" != "$got_tree" ]; then
		fail "ebpf/ changed after the prebuilt lane was generated (tree ${got_tree} vs manifest ${want_tree}) — run ./scripts/release/refresh-prebuilt.sh and commit ebpf-prebuilt/. A locally MODIFIED tracked file under ebpf/ trips this too (a local pro build rewriting ebpf/Cargo.lock is the known shape): git status -- ebpf/ shows the churn — restore it before refreshing, or the refresh pins the churn"
	else
		pass "prebuilt objects pin the live ebpf/ tree (${got_tree:0:12}...)"
	fi

	# ── 4. no tracked file under ebpf/ hides churn from the pin ────
	# The phantom-pin guard (NIGHT-repair-1): the tree hash in row 3
	# reads ON-DISK content over the tracked list, so a file hidden
	# behind assume-unchanged (h) or skip-worktree (S) hashes its
	# local churn into the pin while the commit stages the old bytes
	# — the pin passes locally, then fails CI's clean checkout. The
	# 2523b7d incident rode exactly this shape; the row refuses it
	# here, at commit time, with the unhide remedy named.
	hidden_churn="$(git ls-files -v -- ebpf/ | awk '$1 ~ /^[hS]$/ {sub(/^[hS] /, ""); print}')"
	if [ -n "$hidden_churn" ]; then
		fail "tracked ebpf/ file(s) hide behind assume-unchanged/skip-worktree flags — the tree pin may describe churn the commit cannot carry ($(echo "$hidden_churn" | tr '\n' ' '))— unhide each (git update-index --no-assume-unchanged --no-skip-worktree <file>), restore or stage the change, and re-run ./scripts/release/refresh-prebuilt.sh"
	else
		pass "no hidden-churn flags under ebpf/ (the pin describes a shippable tree)"
	fi
fi

if [ "$FAILED" -eq 0 ]; then
	echo "OK: ebpf-prebuilt lane in parity (objects + manifest + ebpf/ tree pin)"
	exit 0
else
	echo "FAIL: ${FAILED} prebuilt-parity failure(s) — the registry lane is not shippable"
	exit 1
fi
