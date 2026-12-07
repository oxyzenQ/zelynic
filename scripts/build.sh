#!/bin/bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zelynic is a Linux eBPF tool; no other OS is supported.
# =============================================================================
# ZELYNIC BUILD AUTOMATION SCRIPT
# =============================================================================
# Optimized build script with intelligent core detection and advanced caching
# Author: rezky_nightky (oxyzenQ)
# Version: (read dynamically from Cargo.toml)

set -euo pipefail

# Source Rust environment if available
# shellcheck disable=SC1091
[ -f "${HOME}/.cargo/env" ] && source "${HOME}/.cargo/env"

# night-cafe-1: the tiers come from the shared brand palette — the
# bash twin of src/output/color.rs — so this surface renders the exact
# values the CLI renders (mono when piped; the legacy RED/GREEN/
# YELLOW/BLUE/CYAN/NC names map onto the tiers inside the palette).
# shellcheck source=scripts/lib/ux_palette.sh
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/ux_palette.sh"

# Configuration with intelligent defaults
readonly PROJECT_NAME="zelynic"
# NIGHT-improve-75: the miri module (stamp contract, status banner,
# nightly runner) lives in its own sourced file, the cosmostrix
# lib/miri.sh split — one concern, one file; the entry script owns
# dispatch only.
# shellcheck source=scripts/lib/miri.sh
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/miri.sh"

# Read version from Cargo.toml (single source of truth)
ZELYNIC_VERSION=$(grep '^version = ' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo "unknown")
readonly ZELYNIC_VERSION

default_target() {
	if command -v rustc >/dev/null 2>&1; then
		local host
		host=$(rustc -vV 2>/dev/null | sed -n 's/^host: //p' || true)
		if [ -n "${host}" ]; then
			echo "${host}"
			return 0
		fi
	fi
	echo "x86_64-unknown-linux-gnu"
}

readonly TARGET="${ZELYNIC_TARGET:-$(default_target)}"
export RUST_BACKTRACE="${RUST_BACKTRACE:-1}"

# Intelligent job calculation: 75% of cores, min 1, max 8 for heat control
calculate_jobs() {
	local cores
	cores=$(nproc 2>/dev/null || echo 4)
	local jobs=$((cores * 3 / 4))
	jobs=$((jobs < 1 ? 1 : jobs))
	jobs=$((jobs > 8 ? 8 : jobs))
	echo "$jobs"
}

MAX_JOBS="${ZELYNIC_JOBS:-$(calculate_jobs)}"
export MAKEFLAGS="-j${MAX_JOBS}"
export CARGO_BUILD_JOBS="${MAX_JOBS}"

# Rust optimization flags
export CARGO_TERM_COLOR=always

# =============================================================================
# Logging Functions
# =============================================================================

# NIGHT-boost-7: log_info/log_step are the banners and step
# headers — the lines -q suppresses. The verdict-bearing calls
# (log_success, log_warning, log_error) always emit: a quiet run
# still shows every per-check OK, every skip warning (a skipped
# gate must never look like a passed one), and every failure.
log_info() {
	if [ "${QUIET:-0}" -eq 0 ]; then
		echo -e "${BLUE}[INFO]${NC} $1"
	fi
}

log_success() {
	echo -e "${GREEN}[OK]${NC} $1"
}

log_warning() {
	echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
	echo -e "${RED}[FAIL]${NC} $1" >&2
}

log_step() {
	if [ "${QUIET:-0}" -eq 0 ]; then
		echo -e "${CYAN}[→]${NC} $1"
	fi
}

cargo_subcommand_available() {
	local subcommand="$1"
	cargo "${subcommand}" --version >/dev/null 2>&1
}

# =============================================================================
# Toolchain & Environment Setup
# =============================================================================

check_rust_toolchain() {
	log_step "Checking Rust toolchain..."

	if ! command -v rustup &>/dev/null; then
		log_error "rustup not installed. Install from: https://rustup.rs"
		exit 1
	fi

	if ! command -v rustc &>/dev/null; then
		log_error "rustc not available in PATH. Install a Rust toolchain with rustup."
		exit 1
	fi

	if [ -z "${TARGET}" ]; then
		log_error "Could not determine Rust host target (TARGET is empty)."
		exit 1
	fi

	# Ensure target is installed (NIGHT-hunt-32: a failed install
	# must not still print "Rust toolchain ready" — the failure used
	# to surface later as a raw cargo build error).
	if ! rustup target list --installed | grep -q "^${TARGET}$"; then
		log_info "Installing target: ${TARGET}"
		if ! rustup target add "${TARGET}"; then
			log_error "rustup could not install target ${TARGET} (network or unknown target)"
			return 1
		fi
	fi

	log_success "Rust toolchain ready"
}

setup_build_cache() {
	log_step "Configuring build acceleration..."

	# Check and setup sccache
	if command -v sccache &>/dev/null; then
		# Disable incremental compilation when using sccache (they conflict)
		export CARGO_INCREMENTAL=0
		export RUSTC_WRAPPER=sccache
		# Start sccache server if not running
		sccache --start-server 2>/dev/null || true
		log_success "sccache enabled (build caching active)"
	else
		# Enable incremental compilation when not using sccache
		export CARGO_INCREMENTAL=1
		log_warning "sccache not found. Install: cargo install sccache --locked"
	fi

	# Check for mold linker. The -D warnings tail is the owner's
	# build law (night-cafe-3): a set RUSTFLAGS env shadows every
	# config rustflags, so the linker-arg exports would otherwise
	# bypass the config's deny — appending it here LAST keeps the
	# law on the build.sh lanes (last lint-spec wins in rustc, so
	# a caller's -A warnings cannot re-enable them).
	if command -v mold &>/dev/null; then
		export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-fuse-ld=mold -D warnings"
		log_success "mold linker enabled (faster linking)"
	elif command -v lld &>/dev/null; then
		export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-fuse-ld=lld -D warnings"
		log_success "lld linker enabled"
	else
		log_warning "Fast linker not found (mold/lld)."
	fi

	# Setup cargo-nextest if available
	if command -v cargo-nextest &>/dev/null; then
		NEXTEST_AVAILABLE=1
		log_success "cargo-nextest available (faster testing)"
	else
		NEXTEST_AVAILABLE=0
		log_warning "cargo-nextest not found. Install: cargo install cargo-nextest --locked"
	fi
}

show_system_info() {
	log_info "Build Configuration:"
	echo "  ├─ OS: $(uname -s) $(uname -m)"
	echo "  ├─ CPU Cores: $(nproc)"
	echo "  ├─ Build Jobs: ${MAX_JOBS}"
	echo "  ├─ Target: ${TARGET}"
	echo "  ├─ Rust: $(rustc --version)"
	echo "  ├─ Cargo: $(cargo --version)"
	echo "  ├─ Incremental: ${CARGO_INCREMENTAL:-1}"
	echo "  └─ Cache: ${RUSTC_WRAPPER:-none}"
}

# =============================================================================
# Dependency Management
# =============================================================================

update_dependencies() {
	log_step "Updating dependencies..."

	if ! cargo update --quiet; then
		log_error "Failed to update dependencies"
		return 1
	fi

	# Security audit
	if cargo_subcommand_available audit; then
		if cargo audit --quiet 2>/dev/null; then
			log_success "Security audit passed"
		else
			log_warning "Security vulnerabilities detected (run 'cargo audit' for details)"
		fi
	else
		log_warning "cargo-audit not installed. Install: cargo install cargo-audit --locked"
	fi

	log_success "Dependencies updated"
}

# =============================================================================
# Build Functions
# =============================================================================

build_debug() {
	log_step "Building debug binary..."

	if cargo build --profile dev --target "${TARGET}" --jobs "${MAX_JOBS}"; then
		local binary="target/${TARGET}/debug/${PROJECT_NAME}"
		local size
		size=$(du -h "$binary" 2>/dev/null | cut -f1 || echo "unknown")
		log_success "Debug build complete (${size})"
		echo "  └─ Binary: ${binary}"
	else
		log_error "Debug build failed"
		return 1
	fi
}

# =============================================================================
# Quality & Lint Functions
# =============================================================================

run_tests() {
	log_step "Running test suite..."

	# --locked (NIGHT-boost-7): CI and the owner's gate must never
	# drift — the lockfile is committed, so a test run that would
	# rewrite it fails instead of silently regenerating it.
	#
	# --no-default-features (NIGHT-ask-2): the LOCAL gate tests the
	# dormant lane explicitly. The default became `ebpf` when the
	# crates.io lane went full-featured, and testing it here would
	# drag the nested nightly eBPF build into every check-all run —
	# heavy work CI owns (the 2-minute check-all cap is an owner
	# rule). The ebpf-feature test lane stays where it always ran:
	# ci.yml's explicit `cargo test --features ebpf --locked`, and
	# clippy --all-features below still compiles the full ebpf
	# surface locally. The dormant contract (the honest-refusal
	# wording test) is ONLY reachable through this leg.
	if [ "${NEXTEST_AVAILABLE:-0}" -eq 1 ]; then
		if cargo nextest run --locked --no-default-features --target "${TARGET}" --jobs "${MAX_JOBS}"; then
			log_success "All tests passed (nextest)"
		else
			log_error "Tests failed"
			return 1
		fi
	else
		if cargo test --locked --no-default-features --target "${TARGET}" --jobs "${MAX_JOBS}" -- --test-threads="${MAX_JOBS}"; then
			log_success "All tests passed"
		else
			log_error "Tests failed"
			return 1
		fi
	fi
}

run_clippy() {
	log_step "Running Clippy linter..."

	# --locked: same lockfile-freeze contract as run_tests above.
	if cargo clippy --locked --target "${TARGET}" --all-targets --all-features -- -D warnings; then
		log_success "Clippy checks passed"
	else
		# NIGHT-hunt-32: a missing component is not a lint verdict.
		if ! cargo clippy --version >/dev/null 2>&1; then
			log_error "cargo clippy is unavailable for this toolchain (component not installed) — run: rustup component add clippy"
		else
			log_error "Clippy found issues"
		fi
		return 1
	fi
}

run_fmt_check() {
	log_step "Checking code formatting..."

	# NIGHT-hunt-32: a missing component is not a formatting verdict.
	if ! cargo fmt --version >/dev/null 2>&1; then
		log_error "cargo fmt is unavailable for this toolchain (component not installed) — run: rustup component add rustfmt"
		return 1
	fi
	if cargo fmt --all -- --check; then
		log_success "Code formatting is correct"
	else
		log_error "Formatting issues found. Run: cargo fmt --all"
		return 1
	fi
}

run_fmt_fix() {
	log_step "Formatting code..."
	cargo fmt --all
	log_success "Code formatted"
}

run_audit() {
	log_step "Running security audit..."

	if ! cargo_subcommand_available audit; then
		log_warning "cargo-audit not installed (skipping). Install: cargo install cargo-audit --locked"
		return 0
	fi

	if cargo audit; then
		log_success "Security audit passed"
	else
		log_warning "Security issues detected"
		return 1
	fi
}

run_deny_check() {
	log_step "Checking dependency policies..."

	if ! cargo_subcommand_available deny; then
		log_warning "cargo-deny not installed (skipping). Install: cargo install cargo-deny --locked"
		return 0
	fi

	if [ ! -f "deny.toml" ]; then
		log_warning "deny.toml not found (skipping cargo-deny). Add deny.toml to enforce policies."
		return 0
	fi

	# The shallow-clone blind spot (the night-verdict-closure-T8 find):
	# cargo-deny shells out to git for the commit timestamp and reads
	# .git/FETCH_HEAD, which a --depth=1 clone only writes on its first
	# fetch. Without it the check dies with the cryptic "failed to get
	# 'FETCH_HEAD' metadata: fatal: not a git repository instead of a
	# verdict. Name the one-command fix where the confusion is born.
	if [ -d ".git" ] && [ -f ".git/shallow" ] && [ ! -f ".git/FETCH_HEAD" ]; then
		log_error "shallow clone without FETCH_HEAD — cargo-deny cannot read the commit metadata it needs. One-command fix: git fetch origin"
		return 1
	fi

	if cargo deny check all; then
		log_success "Dependency policy checks passed"
	else
		log_error "Dependency policy violations found"
		return 1
	fi
}

run_policy_check() {
	log_step "Running repository policy checks..."

	if python3 scripts/gates/check-policy.py; then
		log_success "Repository policy checks passed"
	else
		log_error "Repository policy checks failed"
		return 1
	fi
}

run_version_anti_pattern_check() {
	log_step "Checking for hardcoded version-string anti-patterns..."

	if [ ! -f "scripts/gates/check-version-anti-patterns.sh" ]; then
		log_error "scripts/gates/check-version-anti-patterns.sh not found"
		return 1
	fi

	if bash scripts/gates/check-version-anti-patterns.sh; then
		log_success "Version anti-pattern check passed"
	else
		log_error "Version anti-pattern check failed (use env!(\"CARGO_PKG_VERSION\") instead)"
		return 1
	fi
}

run_version_family_sync_check() {
	log_step "Checking crate-family version sync..."

	if [ ! -f "scripts/gates/check-version-family-sync.sh" ]; then
		log_error "scripts/gates/check-version-family-sync.sh not found"
		return 1
	fi

	if bash scripts/gates/check-version-family-sync.sh; then
		log_success "Version family sync passed"
	else
		log_error "Version family sync failed (heal with ./scripts/dev/version-to.sh <version>)"
		return 1
	fi
}

run_comprehensive_check() {
	local failed=0

	if [ "${QUIET:-0}" -eq 0 ]; then
		echo ""
		log_info "=== Comprehensive Code Quality Check ==="
		echo ""
	fi

	check_rust_toolchain || failed=$((failed + 1))
	run_fmt_check || failed=$((failed + 1))
	run_clippy || failed=$((failed + 1))
	run_tests || failed=$((failed + 1))
	run_audit || failed=$((failed + 1))
	run_deny_check || failed=$((failed + 1))
	run_policy_check || failed=$((failed + 1))
	run_version_anti_pattern_check || failed=$((failed + 1))
	run_version_family_sync_check || failed=$((failed + 1))

	if [ "${QUIET:-0}" -eq 0 ]; then
		echo ""
	fi
	if [ $failed -eq 0 ]; then
		log_success "All quality checks passed!"
		return 0
	else
		log_error "$failed check(s) failed"
		return 1
	fi
}

run_quick_check() {
	log_step "Running quick checks..."
	run_fmt_check && run_clippy
}

# =============================================================================
# Utility Functions
# =============================================================================

clean_build() {
	log_step "Cleaning build artifacts..."
	cargo clean
	if command -v sccache &>/dev/null; then
		sccache --zero-stats 2>/dev/null || true
	fi
	log_success "Build artifacts cleaned"
}

show_cache_stats() {
	if command -v sccache &>/dev/null; then
		echo ""
		log_info "=== Build Cache Statistics ==="
		sccache --show-stats
	else
		log_warning "sccache not available"
	fi
}

# =============================================================================
# Help
# =============================================================================

show_help() {
	cat <<EOF
╔════════════════════════════════════════════════════════════════╗
║           zelynic Build Script - v${ZELYNIC_VERSION}                  ║
║        Per-app network rate limiter for Linux                ║
╚════════════════════════════════════════════════════════════════╝

USAGE:
    ./scripts/build.sh [COMMAND] [OPTIONS]

COMMANDS:
    debug           Build debug version (default)
    test            Run test suite
    miri            Miri UB verification on the pure-Rust pin families
                    (nightly; stamp-cached; NIGHT-improve-75)

    check           Quick checks (fmt + clippy)
    check-all       Recommended local quality gate (fmt + clippy + test
                    + audit + deny + policy + version anti-pattern)
    fmt             Format code
    clean           Clean build artifacts
    update          Update dependencies and audit

    stats           Show build cache statistics
    help            Show this help

PRODUCT BUILDS (NIGHT-cleanup-3): this script is the CHECK
orchestrator — release binaries do not come from here. Build with
./scripts/dev/bootstrap-ebpf.sh (the flagship, cargo pro-native-musl
— musl is the only libc shape, night-dragon-maintenance-6), then
land it on PATH yourself (cp
target/x86_64-unknown-linux-musl/pro-native-musl/zelynic
~/.local/bin/ — the release payload is that one file; the uninstall
tool stays: ./scripts/package/uninstall.sh). The old
basic-profile release/release-debug/ci/all/bench subcommands were
retired: nobody called them, cargo bench had zero [[bench]]
targets to run, and a plain --profile release path contradicts
the pro-native mandate.

OPTIONS:
    --no-cache      Disable build caching
    --verbose       Enable verbose output
    --quiet, -q     Essentials only: per-check OK / warning / failure
                    lines, no banners or step headers (the CI shape;
                    NIGHT-boost-7)

MIRI OPTIONS (NIGHT-improve-75, with the miri command only):
    --filter <pat>  Narrow the miri scope to one substring (partial
                    run; the stamp is not updated)
    --no-install    Never auto-install nightly/miri (fail if missing;
                    the CI contract)
    --full          Run the entire test suite under miri (slow;
                    binary-spawning and root-gated families fail)

ENVIRONMENT VARIABLES:
    ZELYNIC_JOBS     Override CPU core limit (default: auto)
    ZELYNIC_TARGET   Override build target (default: rustc host target)
    RUST_BACKTRACE   Control backtrace verbosity (default: 1)

EXAMPLES:
    ./scripts/build.sh check-all                # Recommended before commits/PRs
    ./scripts/build.sh check-all -q             # Essentials only (CI shape)
    ./scripts/build.sh debug                    # Debugger-ready dev build
    ZELYNIC_JOBS=4 ./scripts/build.sh test      # Tests capped at 4 cores

TOOLS INTEGRATION:
    sccache   - Build caching (install: cargo install sccache)
    nextest   - Fast test runner (install: cargo install cargo-nextest)
    audit     - Security auditing (optional; missing tool warns/skips)
                install: cargo install cargo-audit --locked
    deny      - Dependency policies (optional; missing tool warns/skips)
                install: cargo install cargo-deny --locked
    miri      - UB verification on nightly (auto-installed; use
                --no-install to refuse the download)
                install: rustup toolchain install nightly --component miri

EOF
}

# =============================================================================
# Argument Parsing
# =============================================================================

VERBOSE=0
NO_CACHE=0
QUIET=0
COMMAND=""

ARGS=()
while [ $# -gt 0 ]; do
	case "$1" in
	--verbose | -v)
		VERBOSE=1
		export RUST_BACKTRACE=full
		shift
		;;
	--no-cache)
		NO_CACHE=1
		unset RUSTC_WRAPPER
		shift
		;;
	--quiet | -q)
		QUIET=1
		shift
		;;
	--filter)
		# NIGHT-improve-75: narrow the miri scope to one substring
		# (e.g. "limiter::during::") — a partial run; no stamp update.
		if [ $# -lt 2 ]; then
			log_error "--filter requires an argument"
			exit 1
		fi
		# shellcheck disable=SC2034 # read by run_miri in lib/miri.sh
		MIRI_FILTER="$2"
		shift 2
		;;
	--no-install)
		# NIGHT-improve-75: the miri run must not download anything
		# (the CI contract — the workflow installs its own toolchain).
		# shellcheck disable=SC2034 # read by run_miri in lib/miri.sh
		MIRI_NO_INSTALL=1
		shift
		;;
	--full)
		# NIGHT-improve-75: run the entire test suite under miri
		# (slow; binary-spawning and root-gated families will fail).
		# shellcheck disable=SC2034 # read by run_miri in lib/miri.sh
		MIRI_FULL=1
		shift
		;;
	help | -h | --help)
		COMMAND="help"
		shift
		;;
	*)
		if [ -z "${COMMAND}" ]; then
			COMMAND="$1"
			shift
		else
			ARGS+=("$1")
			shift
		fi
		;;
	esac
done

if [ "${VERBOSE}" -eq 1 ]; then
	set -x
fi

# =============================================================================
# Main Execution
# =============================================================================

main() {
	# Ensure we're in a Rust project
	if [ ! -f "Cargo.toml" ]; then
		log_error "Not in a Rust project directory (Cargo.toml not found)"
		exit 1
	fi

	# `help` is pure documentation — skip the cache setup so it stays
	# quiet, and skip the miri banner (nothing built, nothing to gate).
	if [ "${COMMAND:-}" = "help" ] || [ "${COMMAND:-}" = "-h" ] || [ "${COMMAND:-}" = "--help" ]; then
		show_help
		exit 0
	fi

	# NIGHT-improve-75: `miri` manages its own toolchain (nightly), so
	# skip the stable toolchain check and the build-cache setup — the
	# sccache RUSTC_WRAPPER and the mold/lld RUSTFLAGS poison the miri
	# build (its rustc is an interpreter wrapper that must not be
	# re-wrapped or re-flagged).
	if [ "${COMMAND:-}" = "miri" ]; then
		run_miri
		exit $?
	fi

	# Setup environment
	if [ $NO_CACHE -eq 0 ]; then
		setup_build_cache
	fi

	# NIGHT-improve-75: the miri stamp banner rides every build/test
	# invocation (cosmostrix's visibility contract) — quiet under -q.
	show_miri_status

	local command="${COMMAND:-debug}"

	if [ ${#ARGS[@]} -ne 0 ]; then
		log_error "Unexpected extra arguments: ${ARGS[*]}"
		echo ""
		show_help
		exit 1
	fi

	case "$command" in
	debug)
		check_rust_toolchain
		show_system_info
		build_debug
		;;
	test)
		check_rust_toolchain
		run_tests
		;;
	check)
		check_rust_toolchain
		run_quick_check
		;;
	check-all | --check-all)
		run_comprehensive_check
		;;
	fmt | format)
		run_fmt_fix
		;;
	clean)
		clean_build
		;;
	update)
		check_rust_toolchain
		update_dependencies
		;;
	stats)
		show_cache_stats
		;;
	help | -h | --help)
		show_help
		;;
	*)
		log_error "Unknown command: $command"
		echo ""
		show_help
		exit 1
		;;
	esac
}

# Execute with error handling
if main "$@"; then
	exit 0
else
	log_error "Build script failed"
	exit 1
fi
