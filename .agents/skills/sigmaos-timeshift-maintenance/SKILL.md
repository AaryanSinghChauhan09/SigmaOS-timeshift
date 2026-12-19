---
name: sigmaos-timeshift-maintenance
description: "Maintain SigmaOS-timeshift (system): System snapshot and restore tool using rsync-style and Btrfs snapshot modes, inspired by Linux Mint Timeshift"
---

# SigmaOS-timeshift Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-timeshift` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-timeshift` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Implemented`
- **Primary Language:** `Rust` · **Source Files:** 7 (2247 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `system-snapshots`, `timeshift-engine`, `snapshot-retention`
- **Depends On:** None declared
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`, `src/main.rs`, `src/sigmasnapshot.rs`, `src/sigmasnapshotmanager.rs`, `src/sigmatimeshift.rs`, `src/snapshot.rs`, `src/snapshot_schedule.rs`

## 3. Domain Rules & Open-Source OS Parity (Storage, Filesystems & Snapshots)

- **Competitor Parity Benchmarks (Internal Reference Only):** Btrfs/ZFS snapshots, Snapper/Timeshift, Nix store immutability, Linux VFS/io_uring.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Use atomic writes (temp file + sync + rename) and transactional rollback for metadata/snapshot operations.
  - Guard against path traversal, symlink races, and partial-write corruption.
  - Validate mount points, filesystem types, and free-space/quota preconditions fail-fast.
  - Support dry-run inspection before destructive disk or snapshot operations.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Add AAA tests for snapshot metadata, rollback recovery, and corrupt-state handling.
- [ ] Verify integration with `90-sigmaos-snapshot.hook` and bootloader recovery entries.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
