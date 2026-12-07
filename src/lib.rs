// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-timeshift — SigmaOS timeshift component inspired by Linux Mint / SigmaOS / Arch Linux.
//!
//! Ordered execution plan: validated steps executed fail-fast, first error aborts.
//! Principles: single responsibility, fail-fast, defensive programming,
//! component isolation, stable API, deterministic tests.

#![forbid(unsafe_code)]

/// Timeshift snapshot module.
pub mod sigmatimeshift;

pub mod sigmasnapshotmanager;

/// Generic filesystem/volume snapshot management (btrfs/zfs/snapper-style).
pub mod sigmasnapshot;

/// Backwards-compatible component handle (kept for existing callers/tests).
#[derive(Debug, Default)]
pub struct Component {
    #[allow(dead_code)]
    name: &'static str,
}

impl Component {
    /// Create the component handle.
    pub fn new() -> Self {
        Self {
            name: "SigmaOS Component",
        }
    }
}

/// Module extracted from the SigmaOS-system monolith.
pub mod snapshot_schedule;

/// Module extracted from the SigmaOS-system monolith.
pub mod snapshot;
