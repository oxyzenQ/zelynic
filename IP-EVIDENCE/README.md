<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# IP-EVIDENCE — the provenance vault of the frozen master identity

This directory is the in-repository evidence vault for the zelynic
master identity, built to the owner's master logo and asset
governance standard: one approved master, permanently frozen,
originality, immutability, integrity, provenance. The selected master
is the single source of truth for the project's visual identity for
the lifetime of the project; this vault carries every committed
byte-state that led to it, so the design history is preserved, not
destroyed, and every claim in here is reproducible by anyone holding
the repository.

## What is evidence here, honestly

Every PNG in this vault was extracted with `git show <commit>:<path>`
from the repository's own history and re-verified byte-exact against
the recorded git blob SHA (`git hash-object` over the extracted bytes
reproduces the history blob). Nothing in this vault is regenerated,
re-encoded, or interpreted: the files are the exact committed bytes,
including the iterations the owner superseded. The deeper creative
record (raw design sources, prompt history, tool parameters beyond
what [assets/tools.md](../assets/tools.md) publishes) stays in the
owner's private vault; this repository vault carries every committed
state and the verifiable trail between them.

## Directory map

- `00-original-master/` — the original artwork the repository first
  carried (2026-05-30), the seed of the identity lineage.
- `01-design-iterations/` — every distinct committed design state
  between the original and the selected master, twelve eras apart and
  byte-distinct, in historical order.
- `02-selected-master/` — the frozen master,
  `zelynic-original-logo-2026.png`, byte-identical to
  [assets/zelynic-original-logo-2026.png](../assets/zelynic-original-logo-2026.png)
  since `b9a7766` (2026-11-28). No redesign after this point; the
  LTS commitment is the owner's declaration, not a placeholder.
- `03-human-design-contributions/` — the human authorship record.
- `04-prompts-and-decisions/` — the decision trail, from the commit
  subjects and the owner's governance declarations.
- `05-source-files/` — the conversion record: every vault file mapped
  to its commit, blob SHA, size, and decode dimensions.
- `manifests/` — the triple-hash integrity manifests.

## Verification protocol — three lanes, run at the repository root

```sh
b3sum -c IP-EVIDENCE/manifests/BLAKE3SUMS
sha512sum -c IP-EVIDENCE/manifests/SHA512SUMS
python3 - <<'PYEOF'
import hashlib, pathlib, sys
failures = 0
for line in pathlib.Path("IP-EVIDENCE/manifests/SHAKE256-512SUMS").read_text().splitlines():
    expected, path = line.split(None, 1)
    path = path.strip()
    actual = hashlib.shake_256(pathlib.Path(path).read_bytes()).hexdigest(64)
    print(f"{path}: {'OK' if actual == expected else 'FAILED'}")
    failures += actual != expected
sys.exit(1 if failures else 0)
PYEOF
```

The three algorithms come from independent designs (BLAKE3, SHA-2,
SHA-3 XOF): no single hash family is a point of failure, and the
digests stay verifiable even if one algorithm's standing changes over
a long horizon. SHAKE256 output is pinned at 64 bytes (512 bits), the
same convention the release-verification lane uses.

This vault manifests cover the vault files themselves. The production
asset set (`assets/`) is pinned separately by the
`assets/signature.b3sum`, `signature.sha512sum`, and
`signature.shake256` sidecars and enforced on every push by the
signature-asset evidence gate (section 24 of
[scripts/gate-keepers.sh](../scripts/gate-keepers.sh)). Two signed
sets, one evidence standard; the ownership and trademark rules live in
[TRADEMARK.md](../TRADEMARK.md) and
[docs/BRANDING.md](../docs/BRANDING.md).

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
