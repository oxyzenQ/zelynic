<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# IP-EVIDENCE timeline — the chronological creation trail

Every row below is a verified git fact: the commit SHA, the artwork
state it introduced (as a git blob), and the event. Rename and backup
events carry the same bytes under a new path and are marked as such —
the vault files hold each distinct byte-state once, and the trail
below records every path it ever lived at. All dates are commit dates
(UTC), all sizes are bytes, all canvases decode at 1254x1254.

| Date | Commit | Event |
| --- | --- | --- |
| 2026-05-30 | `bf0f4583` | `assets/oxy-logo-orig.png` added (blob `22962fd3`, 1,436,441 B) — the original artwork, vaulted at `00-original-master/` |
| 2026-06-01 | `ce490100` | the zelynic rebrand: `oxy-logo-orig.png` deleted, `zelynic-logo.png` added carrying the same blob `22962fd3` — a rename, not a new artwork |
| 2026-06-04 | `35e53e9e` | `assets/zelynic-new-logo.png` added (blob `d0b5e2e4`, 1,379,870 B) |
| 2026-06-22 | `f5919b20` | `zelynic-logo.png` and `zelynic-new-logo.png` deleted; `assets/zelynic-logo-master.png` added (blob `30d99629`, 1,722,928 B) |
| 2026-10-27 | `9ae9ac21` | `zelynic-logo-master.png` deleted; `assets/zelynic-original-logo-2026.png` added (blob `0241661b`, 1,385,777 B) — first state of the 2026 name |
| 2026-10-30 | `68692d27` | original-2026 upgraded (blob `f55b649f`, 1,762,778 B); `assets/zelynic-original-logo-2026-old.png` added as a backup of the prior state (same blob `0241661b`) |
| 2026-11-02 | `91b0aec3` | original-2026 upgraded (blob `5172f569`, 1,413,927 B); the `-old` backup deleted |
| 2026-11-10 | `b806b782` | original-2026 upgraded, "upgrade final logo" (blob `e50e845e`, 1,447,906 B) |
| 2026-11-11 | `3d581683` | original-2026 upgraded, "upgrade peak final logo, signed." (blob `19c939a5`, 1,356,237 B) |
| 2026-11-28 | `25891b37` | `assets/z.png` added, "add candidate final logo" (blob `cd1410bf`, 1,341,144 B) |
| 2026-11-28 | `fd9bb575` | the night-cafe-mclaren-6 pass ships the rounded z artwork (blob `aa6b77b4`, 1,437,313 B) and retires the original-2026 logo wholesale |
| 2026-11-28 | `91aac82d` | "upgrade peak final logo, signed." (blob `d1b5f2e3`, 1,323,822 B) |
| 2026-11-28 | `9c6c210b` | the tools.md rounded-corner pass applied (blob `94406b23`, 1,311,465 B) — the final artwork bytes |
| 2026-11-28 | `b9a7766` | `z.png` renamed to `assets/zelynic-original-logo-2026.png` (same blob `94406b23`): the selected master frozen under its 2026 name |
| 2026-11-29 | gate section 24 | the night-art-master-1 evidence standard joined: the three-lane sidecars over the production asset set plus the wholesale gate that owns them (`224eb79` carries the CI repair) |
| 2026-11-30 | `bc3ac4b` | the signature-evidence protocol independently reproduced on a fresh clone; the zejtron reference manifests cross-verified |
| 2026-11-30 | this commit | `IP-EVIDENCE/` created at the owner's mandate: all twelve distinct committed artwork states vaulted byte-exact, with triple-hash manifests |

## The frozen point

The owner's declaration is explicit: the selected master is permanent
— no redesign, regeneration, replacement, or reinterpretation for the
lifetime of the project; only technically necessary conversions that
preserve the original visual identity are permitted. After
`b9a7766` (2026-11-28) the artwork bytes at
`assets/zelynic-original-logo-2026.png` are immutable; any future
commit that changes them is a governance violation by definition, and
the three-lane sidecars plus this vault make it detectable on sight.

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
