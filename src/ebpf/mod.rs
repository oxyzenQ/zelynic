// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! eBPF observer + limiter engine — real kernel-level traffic observation and enforcement.
//!
//! The cosmic dragon architecture: pure eBPF, no userspace backend fallback.
//! Every command under this module compiles only with the `ebpf`
//! feature enabled.

#[cfg(feature = "ebpf")]
pub mod bpf_syscall;
#[cfg(feature = "ebpf")]
pub mod bypass;
#[cfg(feature = "ebpf")]
pub mod connections;
#[cfg(feature = "ebpf")]
pub mod display;
#[cfg(feature = "ebpf")]
pub mod display_json;
#[cfg(feature = "ebpf")]
mod display_json_recwn;
#[cfg(feature = "ebpf")]
mod display_json_ring;
#[cfg(feature = "ebpf")]
mod display_json_window;
#[cfg(feature = "ebpf")]
mod display_lines;
// night-verify-final (schema v33): the RECWN lane's derivation and
// line, split out of display.rs at the 600-LOC owner cap (the
// display_lines discipline — display.rs re-exports the items, the
// paths ride unchanged).
#[cfg(feature = "ebpf")]
pub(crate) mod display_order;
#[cfg(feature = "ebpf")]
mod display_recwn;
#[cfg(feature = "ebpf")]
pub mod embedded;
pub mod helper_ladder;
pub mod host_caps;
#[cfg(feature = "ebpf")]
pub mod identity;
pub mod kernel_floor;
#[cfg(feature = "ebpf")]
pub mod limiter;
#[cfg(feature = "ebpf")]
pub mod loader;
#[cfg(feature = "ebpf")]
pub mod lock;
#[cfg(feature = "ebpf")]
pub mod pin;
#[cfg(feature = "ebpf")]
pub mod render;
#[cfg(feature = "ebpf")]
pub mod trace;
