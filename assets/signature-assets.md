<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# signature assets

Three-lane evidence checksums for every image under `assets/` and for
the D5 GPG trust anchors under `assets/gpg/` — the authenticity
record for LTS usage. BLAKE3 is the fast primary lane, SHA-512 the
classical independent lane, and SHAKE256 (NIST SHA-3 XOF, fixed
64-byte output) the algorithm-diversity lane: three hash families,
one signed set, so no single digest or toolchain revision stands
between an asset and its proof. A logo that does not reproduce its
digests here is a fake, a duplicate, or a silent re-encode, and none
of those ships: the digests are the one command any release, mirror,
or fork page can run before trusting an image file. The same run also
pins the maintainer key itself: a swapped or re-keyed
`maintainer-9877FF11433117A3.asc` fails by name before it can vouch
for anything. The lane set matches the release tarballs' own
triple-checksum proof (SHA-512 + BLAKE3 + SHAKE256,
[VERIFY_RELEASE.md](../docs/VERIFY_RELEASE.md)) — one evidence
standard across the project.

The image digests were computed with `b3sum` 1.8.7 (the BLAKE3 reference
tool — the same digest family gate 18's prebuilt-parity check pins)
over the tracked bytes at night-dragon-maintenance-X1 time, 2026-11-02;
the two `assets/gpg/` anchors joined the signed set on 2026-11-23 as
the night-solid-defense-2 follow-up, same tool, same tracked-bytes
rule; the logo row refreshed on 2026-11-28 when the final rounded
artwork (the tools.md roundrectangle pass over the picked master)
landed as `assets/zelynic-original-logo-2026.png` and the interim
`z.png` name left the tracked set; and the SHA-512 plus SHAKE256
lanes joined on 2026-11-29 as the night-art-master-1 evidence
standard, same signed set, each lane generated over the identical
tracked bytes; and the two `assets/gpg/` anchor rows refreshed on
2026-12-07 for the night-cyber-blade-1 LTS key rotation — the pinned
identity moved to primary
`42A3798A67CAA831A6B3A9269877FF11433117A3` (SIGN-CI release subkey
`04A4E2E83F008DB5EDD3E3C8FE651912005874A7`), key material verified
against keyserver.ubuntu.com and keys.openpgp.org and the owner's
GitHub gpg_keys record before the re-anchor, same tool, same
tracked-bytes rule. The
machine-readable sidecars are
[signature.b3sum](signature.b3sum),
[signature.sha512sum](signature.sha512sum), and
[signature.shake256](signature.shake256), kept in `digest  path`
format so the checks below are the whole protocol.

## signed set

| file | bytes | blake3 digest (b3sum) |
|------|------:|-----------------------|
| assets/eagle-eyes-depth.png | 113,395 | `5f1f2a834ebfd65dbe8e8900180930ca8b23358c90cba8bbdaacdef01c708c81` |
| assets/eagle-eyes.png | 106,092 | `4f0859d19ffbf5ca60f591a269f79c4038f9b2a59735ec4f91872ce89e038efa` |
| assets/gpg/maintainer-9877FF11433117A3.asc | 2,528 | `a7920f4822537ea11e83c034e52c48b7f176f34533df988911f4de7f26575e09` |
| assets/gpg/pinned-maintainer-fpr.txt | 40 | `82e5cf3a2f5d54cde3ac6023c164444c6a0841b0c37a5aef2429cea95a05b14f` |
| assets/zelynic-original-logo-2026.png | 1,311,465 | `98545ef7a973f4a7b01cb17b6bdb41fdad473dbe15d0ef177172a0dbdbedb63b` |

`assets/tools.md` and this file are documentation, not artifacts, so
they stay outside the signed set — and the sidecar can never cover
itself. The two `assets/gpg/` files are the deliberate exception:
not images, but trust anchors (`build/gpg.rs` imports the key and
`sig_commit_sig.rs` reads the pinned fingerprint through
`include_str!`), so their bytes belong in the record. One caveat
travels with the key: re-exporting the maintainer key with a new UID
or a pushed-out expiry changes the armored bytes and moves the
`.asc` digest — a legitimate change, but the commit message must say
so, same as a re-encoded logo.

## verify

From the repository root. Lane one needs b3sum on PATH (Ubuntu 24.04
ships the package; otherwise `cargo install b3sum --locked`); lane
two needs only GNU coreutils; lane three needs any Python 3 — the
same choice VERIFY_RELEASE.md makes for the tarballs, because
openssl's `-shake256` default output length varies by version and
distro while `hashlib.shake_256(...).hexdigest(64)` is fixed and
consistent:

    b3sum -c assets/signature.b3sum
    sha512sum -c assets/signature.sha512sum

    while read -r expected path; do
        computed=$(python3 -c "import hashlib,sys; \
print(hashlib.shake_256(open(sys.argv[1],'rb').read()).hexdigest(64))" "$path")
        [ "$computed" = "$expected" ] && echo "$path: OK" || echo "$path: FAILED"
    done < assets/signature.shake256

Every line prints OK, or the lane exits non-zero (lanes one and two)
or prints FAILED (lane three) naming the file that failed or went
missing — treat any such verdict as a fake or corrupted asset and do
not ship it. One lane disagreeing with the others is itself a
finding: regenerate nothing until the cause is named in a commit.

The wholesale gate runs this protocol automatically now:
`scripts/gates/check-signature-assets.sh`, wired as the
gate-keepers section 24, executes all three lanes on every push,
holds the set contract (three sidecars, one identical path set, the
extend inventory), and sweeps magic bytes so an image in a format
the extend pattern does not name fails by name. The b3sum lane
skips with a warning on a minimal machine without the tool; the CI
wholesale seat installs the pinned version and enforces the lane
there.

The same protocol covers the provenance vault: the
[IP-EVIDENCE](../IP-EVIDENCE/README.md) manifests
(`BLAKE3SUMS`, `SHA512SUMS`, `SHAKE256-512SUMS`) pin all twelve
committed artwork states and the vault records with the same three
algorithms, so a swapped or re-encoded historical state fails the
same way the production set does. This production signed set covers
`assets/` only; the vault set covers `IP-EVIDENCE/` only; the two
sets are disjoint by construction and each is complete over its
tree.

## extend

When a file joins or leaves the signed set (new image, re-encode,
key re-export), regenerate all three sidecars over the same set in
the same commit — one lane refreshed without its siblings is the
drift the set exists to prevent. The three regeneration commands
(png, webp, jpg, and any future raster format land here the same
way; everything under `assets/gpg/` rides along as trust anchors):

    find assets -type f \( \( -name '*.png' -o -name '*.webp' \
        -o -name '*.jpg' -o -name '*.jpeg' \) \
        -o -path 'assets/gpg/*' \) | sort | xargs b3sum \
        > assets/signature.b3sum

    find assets -type f \( \( -name '*.png' -o -name '*.webp' \
        -o -name '*.jpg' -o -name '*.jpeg' \) \
        -o -path 'assets/gpg/*' \) | sort | xargs sha512sum \
        > assets/signature.sha512sum

    find assets -type f \( \( -name '*.png' -o -name '*.webp' \
        -o -name '*.jpg' -o -name '*.jpeg' \) \
        -o -path 'assets/gpg/*' \) | sort | while read -r f; do
        printf '%s  %s\n' "$(python3 -c "import hashlib,sys; print(hashlib.shake_256(open(sys.argv[1],'rb').read()).hexdigest(64))" "$f")" "$f"
        done > assets/signature.shake256

1. Run the three commands from the repository root.
2. Update the table above in the same commit — the doc and the
   sidecars must never disagree about the signed set.
3. State why the bytes changed in the commit message (new artwork,
   re-export, toolchain bump, key refresh): a digest that moves
   without an explanation is the duplicate the signed set exists to
   catch.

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
