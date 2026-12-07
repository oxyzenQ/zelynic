#!/bin/bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
#
# Wrapper for Python deep benchmarking engine.
# Bash for quick run, Python for beast — per project rules.
#
# Usage:
#   sudo ./scripts/bench/benchmarking.sh                # full run
#   sudo ./scripts/bench/benchmarking.sh --quick        # quick (3 iterations)
#   sudo ./scripts/bench/benchmarking.sh --json         # machine-readable
#   sudo ./scripts/bench/benchmarking.sh --stress 60    # 60s stress test

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec python3 "${SCRIPT_DIR}/benchmarking.py" "$@"
