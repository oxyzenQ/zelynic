<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Decisions — the recorded creative and governance trail

Every decision below is sourced from the repository's own records:
commit subjects, the signed asset-set documents, and the owner's
published governance declarations. Nothing here is reconstructed from
memory; where a decision lives only in the owner's private vault, that
boundary is stated instead of filled with invention.

## 1. The identity evolves, one era at a time (2026-05-30 to 2026-11-11)

The artwork moved through seven named eras — the original oxy artwork,
the zelynic rebrand rename, the new-logo pass, the logo-master pass,
and five committed upgrades of the first-generation
original-2026 logo. Each era replaced the previous one wholesale in
`assets/`, and the commit subjects carry the intent
("update logo", "upgrade logo", "upgrade final logo",
"upgrade peak final logo, signed."). No iteration was destroyed:
superseded states stayed retrievable in git history, which is the
archive this vault now surfaces.

## 2. The z lineage replaces the gen1 logo (2026-11-28)

On 2026-11-28 the owner added a candidate final logo as `assets/z.png`
(`25891b37`), shipped the rounded z artwork and retired the
original-2026 logo wholesale in the same pass (`fd9bb575`), applied
the peak-final upgrade (`91aac82d`) and the tools.md rounded-corner
pass (`9c6c210b`), and then restored the 2026 logo name
(`b9a7766`). The gen1 lineage was retired deliberately, not lost;
all five of its committed states sit in `01-design-iterations/`.

## 3. The freeze decision (2026-11-28)

`b9a7766` is the freeze point: the final rounded artwork
(blob `94406b23`, 1254x1254, 1,311,465 bytes) became
`assets/zelynic-original-logo-2026.png`, the one and only original
master. The owner's governance declaration is the authority: no
redesign, regeneration, replacement, or reinterpretation for the
lifetime of the project; only technically necessary asset conversions
that preserve the original visual identity. LTS means the design is
frozen and the engineering continues.

## 4. The evidence standard (2026-11-29)

night-art-master-1 established that the master bytes are pinned, not
just committed: the three-lane checksum set (BLAKE3, SHA-512,
fixed-64-byte SHAKE256) over the production asset set
(`assets/signature.b3sum`, `signature.sha512sum`,
`signature.shake256`), with the wholesale gate section 24 owning the
lanes on every push. The protocol was verified real — including a
negative battery that proves it fails closed — and independently
reproduced on a fresh clone on 2026-11-30 (`bc3ac4b`).

## 5. The in-repository vault decision (2026-11-30)

The owner mandated that the evidence vault live in the repository,
mirroring the sibling project's `IP-EVIDENCE/` structure, so the
provenance trail ships with the code it protects. This directory is
that mandate executed: twelve committed byte-states extracted
byte-exact, the decision and human records written from verifiable
history, and the triple-hash manifests over all of it. The deep
creative record that predates the first commit (raw sources, prompt
history) remains in the owner's private vault by policy — the
boundary is recorded, not papered over.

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
