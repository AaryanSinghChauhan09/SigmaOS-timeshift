# SigmaOS-timeshift

System snapshot and restore tool using rsync-style and Btrfs snapshot modes for SigmaOS

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `system-snapshots`, `timeshift-engine`, `snapshot-retention`
- **Depends on:** none declared
- **Test evidence:** `Compiles and passes AAA unit tests`
- **Next milestone:** Hardware and runtime integration

## Modules

- `sigmasnapshot`
- `sigmasnapshotmanager`
- `sigmatimeshift`
- `snapshot`
- `snapshot_schedule`

## Overview

System snapshot and restore engine for SigmaOS — Merkle-verified,
content-addressed snapshots of system state.

- **Category:** Utilities
- **Engine:** snapshot
- **Language:** Rust

## What it does

The crate provides the snapshot engine behind the shipped
`sigmaos-timeshift` tool. `SystemSnapshotManager` captures system state
(`/etc` state files) through a pluggable `SnapshotStorage` backend:

- `FileSnapshotStorage` — plain file-based store
- `MerkleSnapshotStorage` — content-addressed store; every snapshot
  carries a Merkle root and `restore` verifies payload integrity
  before returning data

Supporting types model snapshot lifecycle (`SnapshotState`,
`SnapshotType`, `SnapshotLevel`), schedules (`SnapshotSchedule` with
enable/disable), policies (`SnapshotPolicy`), and profile generations
(`SovereignProfileManager` for generation rollback).

## CLI

```
sigmaos_timeshift create <name> [description]   # capture system state
sigmaos_timeshift list                          # id, name, size, time
sigmaos_timeshift restore <id> [--out FILE]     # verify + extract payload
sigmaos_timeshift delete <id>                   # remove a snapshot
sigmaos_timeshift info                          # store path + counts
```

`restore` prints the verified payload to stdout, or writes it to `FILE`
with `--out`.

## Store location

`$SIGMAOS_SNAPSHOT_STORE` → `$XDG_DATA_HOME/sigmaos/timeshift-store` →
`~/.local/share/sigmaos/timeshift-store` → `/tmp/sigmaos-timeshift-store`.

## Scope

This crate is the **snapshot engine**. Related but distinct components:

- **SigmaOS-snapshot** — snapshot *metadata registry* and the
  `sigmaos-snapshot` command surface (record tracking, not the copy
  engine).
- **SigmaOS-rollback** — *policy/orchestration* for pre-update snapshots
  and restore-on-failure.
- The ISO ships a bash counterpart at `usr/local/bin/sigmaos-timeshift`
  (create/list/restore/delete, `SIGMAOS_NONINTERACTIVE` bypass) — keep
  behavior consistent between the two.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-snapshot](https://github.com/AaryanSinghChauhan09/SigmaOS-snapshot) — snapshot metadata registry
- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback) — transactional rollback
- [SigmaOS-btrfs-subvols](https://github.com/AaryanSinghChauhan09/SigmaOS-btrfs-subvols) — Btrfs subvolume management
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — ISO build system

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-timeshift)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
