#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: UNIX-only (Linux). zelynic is a Linux-only tool.
#
# ZELYNIC AXP1-ZnQ PROBE CORE - the shared reachability probe behind
# the repos-for-ci catalog (Architect's eXecution Protocol 1)
#
"""The one probe both AXP1-ZnQ (Architect's eXecution Protocol 1)
commands ride (night-learning-into-darkness-1): the failover resolver
(scripts/dev/axp1znq_resolve.py) walks a catalog serially and stops at
the first live address, and the Sunday refresher
(scripts/dev/axp1znq_refresh.py) probes the whole catalog concurrently
and rewrites it around the survivors. One probe shape keeps the two
verdicts comparable - a mirror the resolver picks and a mirror the
refresher keeps are measured the same way, so the failover pick never
contradicts the weekly catalog.

The catalog law (repos-for-ci/*.txt):

  - one address per line; the address IS the whole trimmed line, so a
    trailing comment on the same line would corrupt the address -
    comments occupy their own line and start with '#';
  - a line with a scheme (https://archive.ubuntu.com/ubuntu) is an
    HTTP(S) address - probed with a real GET, TLS verified with the
    runner's own CA store (a cert failure is DOWN, never ignored);
  - a bare host:port (dns.example.com:53) is a TCP address - probed
    with a socket connect (the DNS-resolver catalog rides this kind
    when its lane adopts the resolver);
  - a bare hostname is accepted and defaults to https (defensive for
    an owner-authored line, never used by the shipped catalog);
  - stdlib only (urllib, socket, concurrent.futures) - no third-party
    dependency joins the maintenance surface, the LTS law;
  - the HTTP probe speaks two clients (night-solid-defense-3): the
    default is this module's own stdlib GET (urllib, UA
    AXP1-ZnQ-probe/1); the opt-in curl client has the walk shell out
    to the curl binary with curl's own default identity, for seats
    whose consumer IS curl. An archive can serve a listing to one
    client and 403 it to another on the same URL (the 2026-12-09
    walker evidence, run 51's slot commit: the stdlib probe read the
    dists/ index 200 in the same second the seat's curl scrape drew
    403 six times), so a listing seat is only judged honestly by the
    client that reads it. The curl client is per-call opt-in - the
    refresher and the apt seats keep the stdlib client - and curl is
    a system binary the seats already depend on, not a Python
    dependency: the stdlib-only law holds.

Every function here is thread-safe and allocation-quiet: the refresher
probes a whole catalog on a thread pool, so nothing in this module
touches shared state.
"""

from __future__ import annotations

import http.client
import socket
import subprocess
import time
import urllib.error
import urllib.request
from dataclasses import dataclass
from datetime import datetime, timezone
from email.utils import parsedate_to_datetime
from typing import List, Optional

VERDICT_PASS = "PASS"
VERDICT_STALE = "STALE"
VERDICT_DOWN = "DOWN"


@dataclass(frozen=True)
class CatalogEntry:
    """One active address line, parsed."""

    lineno: int
    raw: str
    kind: str  # 'http' or 'tcp'
    target: str  # the full URL, or host:port


@dataclass(frozen=True)
class ProbeResult:
    """The verdict for one catalog entry, shared by both commands."""

    verdict: str  # VERDICT_PASS / VERDICT_STALE / VERDICT_DOWN
    latency_ms: Optional[int]  # the successful attempt's round trip
    age_days: Optional[int]  # index age for probed repo paths, else None
    detail: str  # the human reason, written into dated catalog comments


def parse_catalog(text: str) -> List[CatalogEntry]:
    """Parse a catalog body into its active address lines, in order."""
    entries: List[CatalogEntry] = []
    for lineno, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if "://" in line:
            entries.append(CatalogEntry(lineno, raw, "http", line))
        elif ":" in line:
            entries.append(CatalogEntry(lineno, raw, "tcp", line))
        else:
            entries.append(CatalogEntry(lineno, raw, "http", f"https://{line}"))
    return entries


def index_age_days(date_header: str, now: datetime) -> Optional[int]:
    """Age in whole days of a repo index from its own Date header.

    The InRelease file a mirror serves carries the archive's publish
    date in the Date header - the honest freshness witness (a mirror
    that answers fast but serves a months-old index is STALE, not
    PASS). Unparsable headers return None and never fabricate an age.
    """
    if not date_header:
        return None
    cleaned = date_header.strip()
    if cleaned.endswith(" UTC"):
        cleaned = cleaned[: -len(" UTC")] + " +0000"
    try:
        published = parsedate_to_datetime(cleaned)
    except (TypeError, ValueError):
        return None
    if published.tzinfo is None:
        published = published.replace(tzinfo=timezone.utc)
    return max(0, int((now - published).total_seconds() // 86400))


def probe_http_curl(
    target: str,
    probe_path: str = "",
    connect_timeout: float = 4.0,
    total_timeout: float = 15.0,
    attempts: int = 2,
    max_age_days: Optional[int] = None,
) -> ProbeResult:
    """Probe one HTTP(S) address as curl, the client-fidelity shape.

    night-solid-defense-3: the seats that read a mirror with curl are
    judged by curl's own identity, not this module's stdlib GET. An
    archive can serve a URL to one client and 403 it to another on
    the same second (the 2026-12-09 walker evidence: the stdlib probe
    read the dists/ listing 200 while the seat's curl scrape drew 403
    six times over a minute), so a seat whose consumer is curl is
    only judged honestly by curl. One curl process per attempt, the
    same verdict contract as probe_http (2xx PASS, freshness off the
    response's own Date header, everything else DOWN with a narrated
    reason); curl's exit status and stderr carry the failure detail
    the same way urllib's exceptions do.
    """
    url = target
    if probe_path:
        url = f"{target.rstrip('/')}/{probe_path.lstrip('/')}"
    last_detail = "no attempt made"
    for attempt in range(1, max(1, attempts) + 1):
        started = time.perf_counter()
        try:
            completed = subprocess.run(
                [
                    "curl",
                    "-fsS",
                    "--connect-timeout",
                    str(int(max(1, connect_timeout))),
                    "--max-time",
                    str(int(max(1, total_timeout))),
                    # %header{date}: one line, the first Date header's
                    # value, empty when absent (curl >= 7.84; the
                    # nested-brace form %{header{date}} parses as a
                    # broken variable on curl 8.x - verified live).
                    "-w",
                    "\n%{http_code} %header{date}",
                    url,
                ],
                capture_output=True,
                text=True,
                timeout=total_timeout + 10.0,
            )
            latency_ms = int((time.perf_counter() - started) * 1000)
            if completed.returncode == 22:
                # curl -f folds a non-2xx into exit 22; the stderr
                # tail names the code. Same contract as urllib's
                # HTTPError branch: an HTTP error is an HTTP verdict,
                # never an "unreachable".
                import re as _re

                code_match = _re.search(r"returned error: (\d{3})", completed.stderr)
                code = code_match.group(1) if code_match else "???"
                last_detail = f"HTTP {code} on the probe path (curl)"
            elif completed.returncode != 0:
                reason = (
                    " ".join(completed.stderr.split())[:120] or f"curl exit {completed.returncode}"
                )
                last_detail = f"unreachable ({reason})"
            else:
                # the stamp is the last line: "200 Wed, 09 Dec 2026 ..."
                # (status, one space, the Date value, possibly empty).
                stamp = completed.stdout.rpartition("\n")[2]
                status_text = stamp.split(" ", 1)[0] if stamp else ""
                date_header = stamp[len(status_text) :].strip()
                try:
                    status = int(status_text)
                except ValueError:
                    status = 0
                if 200 <= status < 300:
                    now = datetime.now(timezone.utc)
                    age = index_age_days(date_header, now)
                    if age is None and max_age_days is not None and probe_path:
                        return ProbeResult(
                            VERDICT_STALE,
                            latency_ms,
                            None,
                            "no freshness witness (Date header missing or unparsable)",
                        )
                    if age is not None and max_age_days is not None and age > max_age_days:
                        return ProbeResult(
                            VERDICT_STALE,
                            latency_ms,
                            age,
                            f"stale index (age {age}d > {max_age_days}d)",
                        )
                    shape = f"HTTP {status} (curl)"
                    if age is not None:
                        shape += f", index age {age}d"
                    return ProbeResult(VERDICT_PASS, latency_ms, age, shape)
                last_detail = f"HTTP {status} on the probe path (curl)"
        except OSError as why:
            reason = " ".join(str(why).split())[:120]
            last_detail = f"unreachable ({reason})"
        except subprocess.TimeoutExpired as why:
            reason = " ".join(str(why).split())[:120]
            last_detail = f"unreachable (curl run over {total_timeout + 10.0:.0f}s: {reason})"
        if attempt < attempts:
            time.sleep(1.0)
    return ProbeResult(VERDICT_DOWN, None, None, f"{last_detail} after {attempts} attempt(s)")


def probe_http(
    target: str,
    probe_path: str = "",
    connect_timeout: float = 4.0,
    total_timeout: float = 15.0,
    attempts: int = 2,
    max_age_days: Optional[int] = None,
) -> ProbeResult:
    """Probe one HTTP(S) address, newest-style, TLS verified.

    The probe GETs the target (plus the probe path when the caller
    wants a repo's real index, e.g. dists/noble/InRelease - the base
    URL answering while the index 404s is a DOWN, the lane cannot apt
    from it). A 2xx verdict reads freshness off the response's own
    Date header and hands the STALE call to the caller's policy.

    Timeout honesty: urllib rides one socket timeout, so this probe
    runs on --total-timeout alone (connect and read share it); the
    --connect-timeout flag binds the TCP kind (probe_tcp), never this
    path - the stdlib-only law keeps it that way. DNS resolution rides
    the OS resolver's own timeout (getaddrinfo carries no stdlib
    timeout): the socket timeout bounds connect and read only, and a
    stalled resolver can add its own seconds on top - the honest
    bound this script can promise starts after the name answers.

    A malformed HTTP conversation (a garbage status line, an
    oversized header line - the classic TLS-terminating middlebox
    failure) raises http.client.HTTPException, which is NOT an
    OSError subclass: the probe catches it explicitly and calls the
    address DOWN, because the flaky-mirror class this catalog exists
    to absorb must never crash the caller's pool.
    """
    url = target
    if probe_path:
        url = f"{target.rstrip('/')}/{probe_path.lstrip('/')}"
    last_detail = "no attempt made"
    for attempt in range(1, max(1, attempts) + 1):
        started = time.perf_counter()
        try:
            request = urllib.request.Request(
                url, method="GET", headers={"User-Agent": "AXP1-ZnQ-probe/1"}
            )
            with urllib.request.urlopen(request, timeout=total_timeout) as response:
                latency_ms = int((time.perf_counter() - started) * 1000)
                status = response.getcode()
                now = datetime.now(timezone.utc)
                age = index_age_days(response.headers.get("Date", ""), now)
                if 200 <= status < 300:
                    if age is None and max_age_days is not None and probe_path:
                        # The freshness witness law (rev 3): when the
                        # caller asked for freshness over a real index
                        # path, a 2xx with no parsable Date header is
                        # STALE - alive-but-unwitnessed is exactly the
                        # lie the catalog must not keep. No probe_path
                        # (or no max_age_days, i.e. the resolver) keeps
                        # the freshness contract out of effect.
                        return ProbeResult(
                            VERDICT_STALE,
                            latency_ms,
                            None,
                            "no freshness witness (Date header missing or unparsable)",
                        )
                    if age is not None and max_age_days is not None and age > max_age_days:
                        return ProbeResult(
                            VERDICT_STALE,
                            latency_ms,
                            age,
                            f"stale index (age {age}d > {max_age_days}d)",
                        )
                    shape = f"HTTP {status}"
                    if age is not None:
                        shape += f", index age {age}d"
                    return ProbeResult(VERDICT_PASS, latency_ms, age, shape)
                return ProbeResult(
                    VERDICT_DOWN, latency_ms, age, f"HTTP {status} on the probe path"
                )
        except urllib.error.HTTPError as why:
            last_detail = f"HTTP {why.code} on the probe path"
        except (urllib.error.URLError, socket.timeout, OSError) as why:
            reason = getattr(why, "reason", why)
            last_detail = f"unreachable ({reason})" if reason else f"unreachable ({why})"
        except http.client.HTTPException as why:
            # BadStatusLine, LineTooLong and friends: a TLS-terminating
            # middlebox or a broken mirror speaking non-HTTP. Not an
            # OSError subclass - without this clause the exception
            # would escape the probe, kill the refresher's thread pool
            # and fail the Sunday lane (the rev-3 audit's live find).
            last_detail = f"malformed HTTP conversation ({why})"
        except ValueError as why:
            return ProbeResult(VERDICT_DOWN, None, None, f"bad address ({why})")
        if attempt < attempts:
            time.sleep(1.0)
    return ProbeResult(VERDICT_DOWN, None, None, f"{last_detail} after {attempts} attempt(s)")


def probe_tcp(
    target: str,
    connect_timeout: float = 4.0,
    attempts: int = 2,
) -> ProbeResult:
    """Probe one host:port address with a plain socket connect.

    The tcp kind expects host:port with an IPv4 or hostname host; a
    bracketed IPv6 literal is not parsed (it lands here as a garbage
    split and DOWNs honestly - the documented limitation, no tcp line
    ships in the catalog today). The port must be in 1-65535: an
    out-of-range port is a bad address (DOWN), never a silent modulo
    wrap that could PASS on the wrong port.
    """
    host, _, port_text = target.rpartition(":")
    if not host or not port_text.isdigit():
        return ProbeResult(VERDICT_DOWN, None, None, f"bad host:port ({target})")
    port = int(port_text)
    if not 1 <= port <= 65535:
        return ProbeResult(VERDICT_DOWN, None, None, f"bad host:port ({target})")
    last_detail = "no attempt made"
    for attempt in range(1, max(1, attempts) + 1):
        started = time.perf_counter()
        try:
            with socket.create_connection((host, port), timeout=connect_timeout):
                latency_ms = int((time.perf_counter() - started) * 1000)
                return ProbeResult(VERDICT_PASS, latency_ms, None, f"TCP {host}:{port} open")
        except OSError as why:
            last_detail = f"no connection ({why})"
        if attempt < attempts:
            time.sleep(1.0)
    return ProbeResult(VERDICT_DOWN, None, None, f"{last_detail} after {attempts} attempt(s)")


def probe_entry(
    entry: CatalogEntry,
    probe_path: str = "",
    connect_timeout: float = 4.0,
    total_timeout: float = 15.0,
    attempts: int = 2,
    max_age_days: Optional[int] = None,
    client: str = "stdlib",
) -> ProbeResult:
    """Dispatch one catalog entry to the probe its kind wants.

    client: "stdlib" (this module's own GET) or "curl" (the walk
    shells out to the curl binary with curl's own default identity -
    night-solid-defense-3, the client-fidelity law: a seat whose
    consumer is curl is judged by curl). The tcp kind ignores the
    client - a socket connect has no HTTP identity to be faithful to.
    """
    if entry.kind == "tcp":
        return probe_tcp(entry.target, connect_timeout=connect_timeout, attempts=attempts)
    http_probe = probe_http_curl if client == "curl" else probe_http
    return http_probe(
        entry.target,
        probe_path=probe_path,
        connect_timeout=connect_timeout,
        total_timeout=total_timeout,
        attempts=attempts,
        max_age_days=max_age_days,
    )
