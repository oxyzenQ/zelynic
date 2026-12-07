<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Source conversion record — every vault file mapped to its history

Each vault PNG is an extraction, not a conversion: the exact committed
bytes were pulled out of git history with `git show <commit>:<path>`
and re-verified byte-exact (`git hash-object` over the extracted file
reproduces the recorded blob SHA). All twelve states decode as valid
PNGs with the canonical PNG signature at 1254x1254, the identity
canvas the lineage has kept since the original 2026-05-30 artwork.

| Vault file | Historical path | Commit | Blob SHA | Bytes |
| --- | --- | --- | --- | --- |
| `../00-original-master/oxy-logo-orig.png` | `assets/oxy-logo-orig.png` | `bf0f4583` | `22962fd3` | 1,436,441 |
| `../01-design-iterations/zelynic-new-logo.png` | `assets/zelynic-new-logo.png` | `35e53e9e` | `d0b5e2e4` | 1,379,870 |
| `../01-design-iterations/zelynic-logo-master.png` | `assets/zelynic-logo-master.png` | `f5919b20` | `30d99629` | 1,722,928 |
| `../01-design-iterations/zelynic-original-logo-2026-gen1-1-initial.png` | `assets/zelynic-original-logo-2026.png` | `9ae9ac21` | `0241661b` | 1,385,777 |
| `../01-design-iterations/zelynic-original-logo-2026-gen1-2-upgraded.png` | `assets/zelynic-original-logo-2026.png` | `68692d27` | `f55b649f` | 1,762,778 |
| `../01-design-iterations/zelynic-original-logo-2026-gen1-3-upgraded.png` | `assets/zelynic-original-logo-2026.png` | `91b0aec3` | `5172f569` | 1,413,927 |
| `../01-design-iterations/zelynic-original-logo-2026-gen1-4-final.png` | `assets/zelynic-original-logo-2026.png` | `b806b782` | `e50e845e` | 1,447,906 |
| `../01-design-iterations/zelynic-original-logo-2026-gen1-5-peak-signed.png` | `assets/zelynic-original-logo-2026.png` | `3d581683` | `19c939a5` | 1,356,237 |
| `../01-design-iterations/z.png-1-candidate.png` | `assets/z.png` | `25891b37` | `cd1410bf` | 1,341,144 |
| `../01-design-iterations/z.png-2-rounded.png` | `assets/z.png` | `fd9bb575` | `aa6b77b4` | 1,437,313 |
| `../01-design-iterations/z.png-3-peak-signed.png` | `assets/z.png` | `91aac82d` | `d1b5f2e3` | 1,323,822 |
| `../02-selected-master/zelynic-original-logo-2026.png` | `assets/zelynic-original-logo-2026.png` | `9c6c210b` | `94406b23` | 1,311,465 |

Blob SHAs above are abbreviated to twelve hex characters; the full
values are pinned by the `manifests/` digest sets, and any reader can
expand them with `git rev-parse <commit>:<path>` at any point in
history.

## Rename and copy events (same bytes, new path — not vaulted twice)

- `ce490100` (2026-06-01): `assets/oxy-logo-orig.png` became
  `assets/zelynic-logo.png` carrying the identical blob `22962fd3` —
  the zelynic rebrand was a rename, not a new artwork.
- `68692d27` (2026-10-30): `assets/zelynic-original-logo-2026-old.png`
  was created as a backup holding the identical blob `0241661b`
  (the 2026-10-27 state), deleted again at `91b0aec3` (2026-11-02).

## Tooling passes on the final lineage

The final z lineage was shaped by the passes the commit subjects name:
the night-cafe-mclaren-6 rounded pass (`fd9bb575`), the peak-final
upgrade (`91aac82d`), and the tools.md rounded-corner pass
(`9c6c210b`). The published tooling reference for those passes is
[assets/tools.md](../../assets/tools.md); the raw design sources stay
in the owner's private vault by policy, and this record covers every
committed byte-state, which is the reproducible portion of the trail.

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
