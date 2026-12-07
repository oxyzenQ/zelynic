#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#
# ZELYNIC SIGNATURE-ASSET EVIDENCE CHECK (night-art-master-1)
#
# The three-lane evidence protocol in assets/signature-assets.md
# (BLAKE3, SHA-512, SHAKE256-64B over the master logo, the eagle-eyes
# and QR artwork, and the D5 GPG trust anchors) existed as
# documentation only: the digests verified by hand once, and no gate
# owned them afterwards. A re-encoded master logo, a swapped QR, or a
# re-keyed maintainer anchor passed every local section and every CI
# lane while the signed set still described the old bytes — the exact
# silent-drift class the signed set exists to prevent, one commit
# away from a fork mirror that trusts the sidecars.
#
# This gate owns the protocol. It runs all three lanes against the
# tracked bytes and enforces the set contract the extend section
# promises: the three sidecars must cover the identical path set, and
# that set must equal the extend pattern's inventory (every raster
# under assets/ plus the assets/gpg/ trust anchors). A fourth sweep
# reads magic bytes so an image in a format the extend pattern does
# not name (gif, ico, svg, webp beyond the pattern's four) fails the
# push instead of escaping both the sidecars and the regeneration
# command. One lane refreshed without its siblings, one asset joined
# without its digests, one digest moved without the bytes — all three
# are findings here, named by path.
#
# Lane tooling mirrors the protocol's own verify section: lane one
# needs b3sum (the CI wholesale seat installs it; a minimal local
# machine skips that lane with a warning), lane two needs only GNU
# coreutils, lane three needs any Python 3 for the fixed-64-byte
# SHAKE256 digest the protocol pins.
#
# Usage: bash scripts/gates/check-signature-assets.sh

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

B3SUM_SIDECAR="assets/signature.b3sum"
SHA512_SIDECAR="assets/signature.sha512sum"
SHAKE_SIDECAR="assets/signature.shake256"

FAILED=0
LANE_MISSING_TOOL=0

# ── The extend pattern's inventory (the doc's own regeneration
#    command, mirrored byte for byte so gate and protocol cannot
#    disagree about what belongs in the signed set).
extend_inventory() {
	find assets -type f \( \( -name '*.png' -o -name '*.webp' \
		-o -name '*.jpg' -o -name '*.jpeg' \) \
		-o -path 'assets/gpg/*' \) | sort
}

sidecar_paths() {
	awk '{print $2}' "$1" | sort
}

# ── Lane 1: BLAKE3 (b3sum). Missing tool = warned skip; the CI
#    wholesale seat installs b3sum and owns the lane there.
echo "lane 1: BLAKE3 (b3sum -c $B3SUM_SIDECAR)"
if command -v b3sum >/dev/null 2>&1; then
	if b3sum -c "$B3SUM_SIDECAR"; then
		echo "OK: lane 1 BLAKE3 — every signed-set digest reproduces the tracked bytes"
	else
		echo "FAIL: lane 1 BLAKE3 — a digest does not match, or a signed-set file is missing or altered"
		FAILED=$((FAILED + 1))
	fi
else
	echo "SKIP: lane 1 b3sum not on PATH (the CI wholesale seat installs it and enforces this lane)"
	LANE_MISSING_TOOL=$((LANE_MISSING_TOOL + 1))
fi

# ── Lane 2: SHA-512 (coreutils — always present on Linux).
echo "lane 2: SHA-512 (sha512sum -c $SHA512_SIDECAR)"
if sha512sum -c "$SHA512_SIDECAR"; then
	echo "OK: lane 2 SHA-512 — every signed-set digest reproduces the tracked bytes"
else
	echo "FAIL: lane 2 SHA-512 — a digest does not match, or a signed-set file is missing or altered"
	FAILED=$((FAILED + 1))
fi

# ── Lane 3: SHAKE256, fixed 64-byte output (the protocol pins
#    hashlib.shake_256(...).hexdigest(64) so openssl's versioned
#    default length cannot move the digest).
echo "lane 3: SHAKE256-64B (python3, fixed 64-byte output)"
if command -v python3 >/dev/null 2>&1; then
	if python3 - "$SHAKE_SIDECAR" <<'PYEOF'; then
import hashlib
import pathlib
import sys

sidecar = pathlib.Path(sys.argv[1])
failures = 0
for line in sidecar.read_text().splitlines():
    parts = line.split(None, 1)
    if len(parts) != 2:
        continue
    expected, path = parts[0], parts[1].strip()
    file = pathlib.Path(path)
    if not file.is_file():
        print(f"{path}: FAILED (missing)")
        failures += 1
        continue
    computed = hashlib.shake_256(file.read_bytes()).hexdigest(64)
    if computed == expected:
        print(f"{path}: OK")
    else:
        print(f"{path}: FAILED")
        failures += 1
sys.exit(1 if failures else 0)
PYEOF
		echo "OK: lane 3 SHAKE256 — every signed-set digest reproduces the tracked bytes"
	else
		echo "FAIL: lane 3 SHAKE256 — a digest does not match, or a signed-set file is missing or altered"
		FAILED=$((FAILED + 1))
	fi
else
	echo "SKIP: lane 3 python3 not on PATH (the CI wholesale seat enforces this lane)"
	LANE_MISSING_TOOL=$((LANE_MISSING_TOOL + 1))
fi

# ── The set contract: three sidecars, one identical path set, and
#    that set equal to the extend pattern's inventory. A one-lane
#    refresh without its siblings, or an asset joined without its
#    digests, is the drift the signed set exists to prevent.
extend_list="$(extend_inventory)" || true
b3_list="$(sidecar_paths "$B3SUM_SIDECAR")"
s512_list="$(sidecar_paths "$SHA512_SIDECAR")"
shake_list="$(sidecar_paths "$SHAKE_SIDECAR")"

echo "set contract: sidecar path sets and the extend inventory must be identical"
set_drift=0
check_pair() {
	local a="$1" b="$2" label="$3"
	local drift
	drift="$(comm -3 --nocheck-order <(printf '%s\n' "$a") <(printf '%s\n' "$b"))"
	if [ -n "$drift" ]; then
		echo "FAIL: sidecar path sets drift ($label):"
		printf '%s\n' "$drift" | awk '{ printf "      %s\n", $0 }'
		set_drift=1
	fi
}
check_pair "$b3_list" "$s512_list" "b3sum vs sha512sum"
check_pair "$b3_list" "$shake_list" "b3sum vs shake256"
check_pair "$s512_list" "$shake_list" "sha512sum vs shake256"

drift="$(comm -3 --nocheck-order <(printf '%s\n' "$extend_list") <(printf '%s\n' "$b3_list"))"
if [ -n "$drift" ]; then
	echo "FAIL: extend inventory vs signed set drift (left = extend pattern, right = sidecars):"
	printf '%s\n' "$drift" | awk '{ printf "      %s\n", $0 }'
	set_drift=1
fi
if [ "$set_drift" -eq 0 ]; then
	echo "OK: set contract — three sidecars and the extend inventory cover the identical $(printf '%s\n' "$b3_list" | grep -c .) path(s)"
else
	FAILED=$((FAILED + 1))
fi

# ── The magic-byte sweep: an image whose format the extend pattern
#    does not name (gif, ico, svg, webp beyond the pattern's four,
#    anything raster) would escape both the sidecars and the
#    regeneration command silently. Any image-like file outside the
#    signed set fails here by name.
escape_found=0
while IFS= read -r file; do
	if python3 - "$file" <<'PYEOF'; then
import pathlib
import sys

data = pathlib.Path(sys.argv[1]).read_bytes()[:16]
kinds = [
    data.startswith(b"\x89PNG"),
    data.startswith(b"\xff\xd8\xff"),
    data.startswith(b"GIF8"),
    data.startswith(b"\x00\x00\x01\x00"),
    data[:4] == b"RIFF" and data[8:12] == b"WEBP",
    data.lstrip()[:4] == b"<svg",
]
sys.exit(0 if any(kinds) else 1)
PYEOF
		echo "FAIL: $file looks like image data but is outside the signed set (join it via the extend commands in assets/signature-assets.md)"
		escape_found=1
	fi
done < <(find assets -type f \
	! -name '*.png' ! -name '*.webp' ! -name '*.jpg' ! -name '*.jpeg' \
	! -name '*.b3sum' ! -name '*.sha512sum' ! -name '*.shake256' \
	! -name '*.md' ! -name '*.txt' ! -name '*.asc')
if [ "$escape_found" -eq 0 ]; then
	echo "OK: magic-byte sweep — no image-format file escapes the signed set"
else
	FAILED=$((FAILED + 1))
fi

# ── The verdict.
echo ""
if [ "$FAILED" -gt 0 ]; then
	echo "FAIL: $FAILED signature-asset evidence finding(s)"
	echo "      regenerate nothing until the cause is named in a commit (assets/signature-assets.md)"
	exit 1
elif [ "$LANE_MISSING_TOOL" -gt 0 ]; then
	echo "OK: evidence verified with $LANE_MISSING_TOOL lane(s) skipped for a missing tool"
	echo "    the CI wholesale seat installs every pinned tool and enforces the skipped lane(s)"
	exit 0
else
	echo "OK: all three lanes reproduce the tracked bytes; the signed set is complete and drift-free"
	exit 0
fi
