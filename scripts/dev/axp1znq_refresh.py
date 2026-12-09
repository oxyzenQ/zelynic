#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: UNIX-only (Linux). zelynic is a Linux-only tool.
#
# ZELYNIC AXP1-ZnQ REFRESHER - the Sunday repos-for-ci catalog pass
# (Architect's eXecution Protocol 1)
#
"""The catalog half of AXP1-ZnQ (Architect's eXecution Protocol 1,
night-learning-into-darkness-1): every Sunday 10:00 WIB the
maintenance lane re-probes the whole repos-for-ci catalog, keeps the
addresses that answer AND serve a fresh index, and writes the file
back so the next week's failover starts from a tested pool - the same
cadence the dependency update rides, sequenced after it so the one
weekly commit carries both.

The write law (mature LTS, minimal owner intervention):

  - survivors keep their authored order - the catalog's shape is the
    owner's trust ranking (canonical first, mirrors after), never a
    latency leaderboard a noisy runner reshuffles weekly;
  - a dead or stale address becomes a dated comment in place
    (`# down 2026-11-27 (unreachable ...) - https://...`), so the
    history stays readable and the owner's next edit can revive it
    by deleting one line;
  - the file is bounded by the 100-line law: over the cap, the OLDEST
    dated dead comments are pruned first, an active address is never
    pruned;
  - the floor law: after a rewrite, fewer active addresses than
    --min-lines (the owner's minimum, 10) is a warning state - the
    pool is thinning and the owner must know; the survivors are real
    so the file still rewrites, the warning rides the summary and the
    CI log, and only a zero-alive pool escalates to the critical
    never-empty guard below;
  - the never-empty guard: a catalog with zero live addresses is NOT
    rewritten (a flaky runner probe must never erase the owner's
    pool) - the lane warns (::warning:: in CI) and names CALL THE
    OWNER in the note, the only critical it escalates;
  - idempotent: unchanged catalog, unchanged file - no catalog write,
    no churn; the commit note (when --note-file is given) still ships
    every pass, so a quiet week's commit body carries the week's
    address verdict (the note-always law, night-solid-defense-2);
  - freshness: an HTTP address probed through --probe-path reads the
    index's own Date header; an index older than --max-age-days is
    STALE and fails the write (the owner asked for repos that are
    updated AND connect stably - alive-but-frozen is a lie the
    catalog must not keep);
  - the refresher never blocks the ship lane: it exits 0 with its
    warnings recorded, exit 1 only when the bot itself cannot run.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

from axp1znq_probe import (
    VERDICT_DOWN,
    VERDICT_PASS,
    parse_catalog,
    probe_entry,
)

DOWN_LINE = re.compile(r"^# down (\d{4}-\d{2}-\d{2}) ")

BANNER = "AXP1-ZnQ (Architect's eXecution Protocol 1) refresher"


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=(
            "AXP1-ZnQ (Architect's eXecution Protocol 1) refresher: re-probe a "
            "repos-for-ci catalog tree and write back the tested survivors."
        )
    )
    parser.add_argument("--root", default="repos-for-ci", help="catalog directory")
    parser.add_argument(
        "--probe-path",
        default="",
        help="path appended to every HTTP address (e.g. dists/noble/InRelease)",
    )
    parser.add_argument("--max-age-days", type=int, default=14, help="index age ceiling (d)")
    parser.add_argument("--max-lines", type=int, default=100, help="per-file line cap")
    parser.add_argument(
        "--min-lines",
        type=int,
        default=10,
        help="active-address floor; below it the lane warns (0 disables)",
    )
    parser.add_argument("--attempts", type=int, default=2, help="probe attempts per address")
    parser.add_argument(
        "--connect-timeout",
        type=float,
        default=4.0,
        help="TCP-kind connect timeout s (HTTP probes ride the total timeout)",
    )
    parser.add_argument("--total-timeout", type=float, default=15.0, help="whole-request timeout s")
    parser.add_argument("--workers", type=int, default=8, help="concurrent probes")
    parser.add_argument(
        "--note-file",
        default="",
        help="commit-note path (maintenance lane); always written when given and not a dry run",
    )
    parser.add_argument("--dry-run", action="store_true", help="report only, write nothing")
    return parser


def dated_comment(today: str, detail: str, target: str) -> str:
    """The in-place tombstone a failed address leaves behind."""
    compact = " ".join(str(detail).split())
    return f"# down {today} ({compact}) - {target}"


def prune_oldest_dead(lines: list, cap: int) -> list:
    """Drop dated tombstones oldest-first until the file fits the cap."""
    while len([line for line in lines if line.strip()]) > cap:
        dated = [
            (index, match.group(1))
            for index, line in enumerate(lines)
            if (match := DOWN_LINE.match(line.strip()))
        ]
        if not dated:
            break
        oldest = min(dated, key=lambda pair: pair[1])[0]
        del lines[oldest]
    return lines


def refresh_one(
    path: Path,
    args: argparse.Namespace,
    today: str,
) -> dict:
    """Probe one catalog file; return the result record (and the new body)."""
    original = path.read_text(encoding="utf-8")
    entries = parse_catalog(original)
    # The duplicate-honesty law (rev 3): duplicate lines name ONE
    # address, so they get ONE probe and ONE shared verdict. Probing
    # each copy separately could split the verdicts across a flaky
    # second, and the rewrite maps lines back to entries by raw text -
    # the first copy's verdict - so divergent copies could tombstone
    # every line while the alive count believed otherwise, writing a
    # zero-active catalog past the never-empty guard. One address, one
    # verdict: the guard's invariant holds by construction.
    unique_entries: dict = {}
    for entry in entries:
        unique_entries.setdefault(entry.raw, entry)
    if not entries:
        return {
            "path": path,
            "changed": False,
            "critical": True,
            "wrote": False,
            "warn": False,
            "summary": f"{BANNER}: {path.name} carries no active address - CALL THE OWNER",
        }

    with concurrent.futures.ThreadPoolExecutor(
        max_workers=min(args.workers, len(unique_entries))
    ) as pool:
        futures = {
            pool.submit(
                probe_entry,
                entry,
                args.probe_path,
                args.connect_timeout,
                args.total_timeout,
                args.attempts,
                args.max_age_days,
            ): entry
            for entry in unique_entries.values()
        }
        verdicts = {
            futures[future]: future.result() for future in concurrent.futures.as_completed(futures)
        }

    alive = sum(1 for r in verdicts.values() if r.verdict == VERDICT_PASS)
    stale = sum(1 for r in verdicts.values() if r.verdict not in (VERDICT_PASS, VERDICT_DOWN))
    down = sum(1 for r in verdicts.values() if r.verdict == VERDICT_DOWN)

    if alive == 0:
        return {
            "path": path,
            "changed": False,
            "critical": True,
            "wrote": False,
            "warn": False,
            "summary": (
                f"{BANNER}: {path.name} 0 alive of {len(unique_entries)} unique address(es) "
                f"({len(entries)} lines) ({down} down, {stale} stale) - "
                "catalog untouched, CALL THE OWNER"
            ),
        }

    new_lines = []
    for raw in original.splitlines():
        entry = unique_entries.get(raw)
        if entry is None:
            new_lines.append(raw)
            continue
        result = verdicts[entry]
        if result.verdict == VERDICT_PASS:
            new_lines.append(raw)
        else:
            new_lines.append(dated_comment(today, result.detail, entry.target))
    new_lines = prune_oldest_dead(new_lines, args.max_lines)
    new_text = "\n".join(new_lines) + ("\n" if original.endswith("\n") else "")

    changed = new_text != original
    summary = (
        f"{BANNER}: {path.name} {alive} alive of {len(unique_entries)} unique address(es) "
        f"({len(entries)} lines), {down} down, {stale} stale "
        f"({'rewrote' if changed else 'no change'})"
    )
    warn = 0 < alive < args.min_lines
    if warn:
        summary += (
            f" (the active pool {alive} is below the "
            f"{args.min_lines}-address floor - CALL THE OWNER)"
        )
    wrote = False
    if changed and not args.dry_run:
        # The atomic-write law (rev 3): a truncate-then-write could
        # leave the catalog partial or empty on a mid-write failure,
        # and the diff gate would ship the wreckage - the exact pool
        # erasure the never-empty guard exists to refuse. Temp file in
        # the same directory, os.replace flips it in one step, the
        # temp never survives a failure to haunt the diff.
        tmp = path.with_name(f".{path.name}.tmp")
        try:
            tmp.write_text(new_text, encoding="utf-8")
            os.replace(tmp, path)
        except BaseException:
            tmp.unlink(missing_ok=True)
            raise
        wrote = True
    return {
        "path": path,
        "changed": changed,
        "critical": False,
        "wrote": wrote,
        "warn": warn,
        "summary": summary,
    }


def main() -> int:
    args = build_parser().parse_args()
    root = Path(args.root)
    if not root.is_dir():
        print(f"AXP1-ZnQ refresher: {root} is not a directory", file=sys.stderr)
        return 1
    catalogs = sorted(root.glob("*.txt"))
    if not catalogs:
        print(f"AXP1-ZnQ refresher: no *.txt catalog under {root}", file=sys.stderr)
        return 1

    today = datetime.now(timezone.utc).date().isoformat()
    records = [refresh_one(path, args, today) for path in catalogs]

    for record in records:
        print(record["summary"])
        if record["critical"]:
            print("::warning::AXP1-ZnQ address refresh hit a critical state - CALL THE OWNER")
        elif record.get("warn"):
            print(
                f"::warning::AXP1-ZnQ address refresh: {record['path'].name} active pool "
                f"below the {args.min_lines}-address floor - CALL THE OWNER"
            )

    # The note-always law (night-solid-defense-2, rev 4): the note
    # ships EVERY pass, never only when a catalog moved. The old
    # only-when-moved posture tied the note's existence to the
    # address lane while the commit lane depends on it - a week
    # where the dependency sweep moved Cargo.lock but no address
    # moved shipped no note, so no artifact existed, and the commit
    # job's download died the hard "Artifact not found" error that
    # continue-on-error absorbed into a red annotation on a green
    # run (the 2026-12-07 Sunday pass, run 50). The note now states
    # the week's address verdict every pass: the moved, critical and
    # below-floor summaries when any of those fired (the note must
    # never lie by omission), and the explicit quiet line when
    # nothing moved. A dry run proves the verdicts and writes
    # nothing, the same law the catalog write carries.
    if args.note_file and not args.dry_run:
        note_lines = [
            r["summary"] for r in records if r["changed"] or r["critical"] or r["warn"]
        ]
        if not note_lines:
            note_lines = [f"{BANNER}: no catalog moved this pass"]
        Path(args.note_file).write_text("\n".join(note_lines) + "\n", encoding="utf-8")
        print(f"AXP1-ZnQ refresher: commit note written to {args.note_file}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
