#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The serde-independence gate (night-independent-5, 2026-12-10).

The S1 removal (night-dragon-maintenance-T1) took serde out of the
root crate and the X1 widening banned the whole serde family in
deny.toml — but the root `cargo deny check all` invocation scans
only the root workspace, and three nested lockfiles sit outside it.
The weekly dependency sweep (scripts/ci/sweep-cargo-workspaces.sh)
walks every committed lockfile, so a banned-family row could move in
the weekly diff without anything failing. The owner reads the weekly
diff to see what moved; a banned-crate row moving reads as the ban
leaking. This gate is the estate-wide eyes deny.toml cannot provide:

  1. root, fuzz and proofs lockfiles carry ZERO serde-family
     packages — the shipped surface and both test instruments are
     hard-clean (proofs joined the zero-set the same day: the
     proptest default-features cut removed the bit-set -> bit-vec
     -> serde chain, the last family member outside ebpf/);
  2. the ebpf lockfile may carry the family ONLY as the documented
     aya-build chain (aya-ebpf's own required build-dependency pulls
     cargo_metadata -> serde/camino/cargo-platform/semver/serde_json
     — upstream-structural, build-host-only). Any consumer of a
     serde-family crate outside the allowlist below fails the push
     by name: a new dependency dragging the JSON stack in through a
     side door gets caught the day it lands, not in a weekly diff;
  3. every committed manifest must be free of serde-family
     dependency rows and serde feature enablements (comment prose
     is exempt — the tombstones documenting the removals stay).

The freeze companion lives in sweep-cargo-workspaces.sh: the sweep
does not move the frozen family rows in ebpf/ (night-independent-5),
while the advisory nets (cargo audit, supplychain-verdict.sh) still
scan every committed lockfile — a frozen advisory turns its lane red
exactly like an unfrozen one.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# The banned family (deny.toml, night-dragon-maintenance-X1).
FAMILY = ("serde", "serde_core", "serde_derive", "serde_json")

# ebpf: the ONLY consumers each family member may have — the
# aya-build -> cargo_metadata build chain as resolved today. The
# exact live graph is asserted in docs/DEPENDENCY_AUDIT.md; a
# consumer not listed here is a NEW surface and fails by name.
EBPF_ALLOWED_CONSUMERS: dict[str, set[str]] = {
    "serde": {"cargo-platform", "cargo_metadata", "semver", "serde_json"},
    "serde_core": {"camino", "cargo-platform", "semver", "serde", "serde_json"},
    "serde_derive": {"serde", "serde_core"},
    "serde_json": {"cargo_metadata"},
}

# The parse canary (night-independent-5): camino -> serde_core is
# part of the documented chain TODAY, so the parser must see it. A
# parser regression that silently drops dependency rows would turn
# every consumer check vacuously green — the canary turns that
# failure mode into a loud red instead. Update it together with the
# allowlist when the documented chain legitimately moves.
EBPF_PARSE_CANARY = ("serde_core", "camino")

# Zero-serde lockfiles: the shipped root surface and both test
# instruments. One family member anywhere in these = fail.
ZERO_LOCKS = (
    "Cargo.lock",
    "fuzz/Cargo.lock",
    "proofs/Cargo.lock",
)

# The manifests that must not declare the family at all. The ebpf
# manifest is included for symmetry: its serde chain is transitive,
# its own dependency table is and stays family-free.
MANIFESTS = (
    "Cargo.toml",
    "ebpf/Cargo.toml",
    "proofs/Cargo.toml",
    "fuzz/Cargo.toml",
)

# A dependency row that names a family crate at the start of the
# line (serde = ..., serde_json = { ... }), and a feature
# enablement that switches a serde feature back on
# (features = ["serde", ...]).
DEP_ROW = re.compile(r"^\s*serde(_json|_core|_derive)?\b\w*\s*=")
FEATURE_ROW = re.compile(r"""features\s*=\s*\[[^\]]*"(serde|serde_json|serde_core|serde_derive)""")

# A dependency entry inside a Cargo.lock dependencies array. Lock v3+
# entries are bare names; tolerate a trailing " version" or
# " (rename)" suffix defensively.
LOCK_DEP = re.compile(r"^\s*\"([^\s\"]+)")

failures: list[str] = []


def parse_lock_packages(path: Path) -> dict[str, set[str]]:
    """Return {package: set(dependency names)} for a Cargo.lock."""
    packages: dict[str, set[str]] = {}
    current: str | None = None
    in_deps = False
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.rstrip()
        if line == "[[package]]":
            in_deps = False
            current = None
            continue
        name = re.match(r'^name = "([^"]+)"', line)
        if name:
            current = name.group(1)
            packages.setdefault(current, set())
            continue
        if line == "dependencies = [":
            in_deps = True
            continue
        if in_deps and line.lstrip() == "]":
            in_deps = False
            continue
        # Lock dependency rows are indented by one space; test the
        # stripped line, never the raw indentation.
        if in_deps and current and line.lstrip().startswith('"'):
            dep = LOCK_DEP.match(line)
            if dep:
                packages[current].add(dep.group(1))
    return packages


def check_lock(rel: str, zero: bool) -> None:
    path = ROOT / rel
    if not path.exists():
        failures.append(f"{rel}: lockfile missing (expected a committed lockfile)")
        return
    packages = parse_lock_packages(path)
    present = sorted(set(packages) & set(FAMILY))
    if zero:
        for crate in present:
            failures.append(
                f"{rel}: banned-family crate '{crate}' present — the zero-serde law "
                f"(night-independent-5) holds for this lockfile"
            )
        if not present:
            print(f"OK   {rel}: zero serde-family packages")
        return
    # ebpf: the family is allowed only inside the documented chain.
    canary_crate, canary_consumer = EBPF_PARSE_CANARY
    consumers_of_crate = {p for p, deps in packages.items() if canary_crate in deps}
    if canary_consumer not in consumers_of_crate:
        failures.append(
            f"{rel}: parse canary tripped — '{canary_consumer}' is not seen consuming "
            f"'{canary_crate}', so the dependency walk is blind or the documented chain "
            f"moved (update EBPF_PARSE_CANARY together with the allowlist)"
        )
    for crate in present:
        consumers = {p for p, deps in packages.items() if crate in deps and p not in FAMILY}
        rogue = sorted(consumers - EBPF_ALLOWED_CONSUMERS.get(crate, set()))
        if rogue:
            failures.append(
                f"{rel}: '{crate}' gained undocumented consumer(s) {rogue} — outside the "
                f"aya-build chain allowlist; a new serde surface must be named and "
                f"approved (check-serde-independence.py)"
            )
        else:
            print(f"OK   {rel}: '{crate}' consumers stay inside the documented aya-build chain")


def check_manifest(rel: str) -> None:
    path = ROOT / rel
    if not path.exists():
        failures.append(f"{rel}: manifest missing")
        return
    for no, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        code = raw.split("#", 1)[0]
        if DEP_ROW.match(code):
            failures.append(f"{rel}:{no}: serde-family dependency row found (banned, deny.toml X1)")
        elif FEATURE_ROW.search(code):
            failures.append(
                f"{rel}:{no}: a serde-family feature enablement found (banned, deny.toml X1)"
            )
    print(f"OK   {rel}: no serde-family dependency rows or feature enablements")


def main() -> int:
    print("serde independence gate (night-independent-5)")
    print(f"family: {', '.join(FAMILY)}")
    print()
    for rel in ZERO_LOCKS:
        check_lock(rel, zero=True)
    check_lock("ebpf/Cargo.lock", zero=False)
    for rel in MANIFESTS:
        check_manifest(rel)
    print()
    if failures:
        print(f"FAIL: {len(failures)} serde-independence violation(s):")
        for item in failures:
            print(f"  - {item}")
        return 1
    print("PASS: the serde ban holds on every committed lockfile and manifest")
    return 0


if __name__ == "__main__":
    sys.exit(main())
