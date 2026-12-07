<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-art-master-1 — the signature-asset evidence verified real, then owned

## 1. The ask and the honest scale of it

The owner's call: verify that the night-art-master-1 evidence work —
the three-lane checksum set over the immutable master identity — is
complete and real, not a gimmick, with proof on the record; skip
over-engineering if the system is already at peak, and update every
reference so nothing goes stale. The honest scale of the ask: the
artwork estate is small (eight tracked files — the master logo, two
eagle-eyes captures, three QR donations, two D5 GPG trust anchors),
so the verification itself is cheap; the real question is whether the
protocol holds under adversarial checks and whether anything
enforces it. Both questions got answers, and one of them was a
finding.

## 2. The proof: three lanes, cross-checked, byte-level

Every claim below was re-run against a fresh clone at main, not taken
from the docs. Lane two (`sha512sum -c assets/signature.sha512sum`)
and lane three (the fixed-64-byte SHAKE256 loop over
`assets/signature.shake256`) print OK on all eight files and exit
zero; both digest columns are 128 hex characters wide as the protocol
pins. Lane one needed the tool: the sandbox carries no Rust
toolchain, so the pinned reference binary (b3sum 1.8.7, the exact
version `scripts/release/refresh-prebuilt.sh` pins) came from the
official BLAKE3 1.8.7 release assets and was cross-checked against a
second, independent implementation — the Python `blake3` wheel —
over all eight files: both implementations produce the same digests
as `assets/signature.b3sum`, eight of eight. Beyond the lanes, four
surfaces were diffed for identity: the markdown table in
`assets/signature-assets.md`, the three sidecars, and the actual
tracked bytes — the path sets are identical (eight entries), every
tabulated byte count matches the real file size, and every tabulated
BLAKE3 digest equals the sidecar row. The images themselves are
sound: all six PNGs carry the canonical PNG signature and decode
dimensions (the master 1254x1254 at 1,311,465 bytes, the eagle-eyes
pair 1076x720 and 1083x717, the QR trio 205x205). The evidence set is
real: the digests genuinely pin the bytes today.

## 3. The hunt find: the lanes were owned by nobody

The verification protocol existed as documentation only. A sweep
across the whole tree — CI workflows, `scripts/gate-keepers.sh` and
its gate family, the self-installing pre-commit hook, the bootstrap —
found no automated step that runs any of the three lanes. The
`b3sum` binaries CI installs served the prebuilt-parity lane only.
So the exact failure the signed set was written to prevent was one
quiet commit away: a re-encoded master logo or a re-keyed
`maintainer-47A50AEF4B65AAC2.asc` would pass every local section and
every CI lane while the sidecars still described the old bytes, and
a fork mirror trusting the sidecars would inherit the lie. The
protocol's own words — "the digests are the one command any release,
mirror, or fork page can run" — describe a command the project
itself never executed automatically. That is the gimmick class the
ask warned about, found and closed.

## 4. What was added: the gate and the negative battery

`scripts/gates/check-signature-assets.sh` now owns the protocol, and
`scripts/gate-keepers.sh` wires it as section 24 so the CI wholesale
seat enforces it on every push. The gate runs all three lanes
against the tracked bytes, then enforces the set contract the extend
section promises: the three sidecars must cover the identical path
set, and that set must equal the extend pattern's inventory (every
raster under `assets/` plus the `assets/gpg/` anchors). A fourth
sweep reads magic bytes so an image in a format the extend pattern
does not name — gif, ico, svg, webp beyond the pattern's four —
fails the push by name instead of escaping both the sidecars and the
regeneration command. Fail-closed is proven, not claimed: a
corrupted SHA-512 row, a dropped SHAKE256 row (sidecar set drift),
and a planted `assets/escape-test.gif` each turned the gate red with
the finding named, exit 1. Lane one skips with a warning when b3sum
is off PATH so minimal machines stay usable; the wholesale seat
installs the pinned tool and owns the lane there.

## 5. The honest residuals

The local sandbox seat carries no Rust toolchain, so the wholesale
run here shows two pre-existing reds identical at a clean checkout —
rustfmt (no cargo) and prebuilt parity (no b3sum until the pinned
binary was placed on PATH, after which the lane read in sync) —
both environmental, both enforced green in CI; seven lint tools
(shellcheck, shfmt, yamllint, actionlint, codespell, markdownlint,
ruff) are absent locally and skip with the summary naming them, the
wholesale seat's documented design. The gate-inventory freeze stays
the owner's call; this record treats section 24 as the
night-art-master-1 lane the evidence standard implies, and the owner
can retire or reshape it with one commit. The private evidence vault
(design iterations, prompts, human contributions) lives outside this
repository by policy and is untouched. CI enforcement of the new
section rides the Gate-keepers workflow on the push that carries it.

## 6. Addendum 2026-11-30 — independently reproduced on a fresh clone, second seat

The record above was re-derived from scratch the next day on a fresh
shallow clone at main (`224eb79`), with the claims treated as claims:
every digest was recomputed by independent implementations, not by
re-reading the doc. The python `blake3` wheel (1.0.11) reproduced the
BLAKE3 lane, `hashlib.sha512` the SHA-512 lane, and
`hashlib.shake_256(..., 64)` the fixed-64-byte SHAKE256 lane — eight
of eight rows in all three lanes, byte-accurate against the tracked
bytes, and all six PNGs decode with canonical magic (the master
1254x1254 at 1,311,465 bytes, the eagle-eyes pair 1076x720 and
1083x717, the QR trio 205x205). The gate ran clean (exit 0) and the
negative battery re-proved fail-closed by hand: one flipped byte in
`assets/qr/bitcoin.png` exited 1 naming the file, a planted
`assets/escape-test.gif` exited 1 naming the escape, and the restored
tree exited 0 again. One check the original record did not carry: the
mature reference standard was cross-verified too — the `zejtron`
`IP-EVIDENCE/manifests/` triple set (BLAKE3SUMS, SHA512SUMS,
SHAKE256-512SUMS, paths relative to `IP-EVIDENCE/`) reproduced eight
of eight rows per lane against its own evidence tree, so the
evidence-hash standard now has two independent repository
implementations whose digests both verify.

The second seat also closed the two environmental reds the original
record left standing, and the recipe is now known end to end. A
minimal rustup install (stable, `--profile minimal`, plus the pinned
`nightly-2026-09-18` toolchain with rustfmt — the version-family gate
already cross-checks every pin) turned rustfmt green; the linter trio
(`ruff`, `codespell`, `yamllint`, all pip-installable) joined; and
`check-prebuilt-parity.sh` was failing on nothing but the missing
digest tool — a wheel-backed `b3sum` equivalent (digests verified
identical to the committed sidecars, and CI runs the pinned Rust
binary) put the ebpf-prebuilt lane in parity, manifest rows and the
`ebpf/` tree pin included. Final local wholesale: 25 passed,
0 failed, 4 skipped (shellcheck, shfmt, actionlint, markdownlint-cli2
— npm/go binaries the wholesale seat documents as CI-owned), exit 0.
The one lane still unreachable locally is clippy-on-host:
`build/preflight.rs` hard-requires `bpf-linker` (pinned 0.11.1) for
the ebpf feature before any clippy run, and compiling that toolchain
pair is exactly the bootstrap work the record already assigns to CI —
fmt, policy, version anti-pattern, family sync (all at
v80.5.0-simple.1, zero drift) and the host test suite all read green
from this seat. No code changed for this addendum: the protocol held
under a second, adversarial pass, so the finding is that there is
nothing to fix — the evidence system is real, enforced, and now
reproduced twice.

<!-- ZELYNIC-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`, `ebpf/src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (target count, LOC, rate bound),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
