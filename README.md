# SigmaOS-timeshift

System snapshot and restore tool using rsync-style and Btrfs snapshot modes, inspired by Linux Mint Timeshift

- **Category:** Utilities
- **Engine:** snapshot
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Scope & Sibling Components

This crate is the **snapshot engine**: rsync-style file-level backups and
Btrfs subvolume snapshots with scheduling — the Rust core behind the shipped
`sigmaos-timeshift` tool.

Related but distinct components:

- **SigmaOS-snapshot** — snapshot *metadata registry* and the
  `sigmaos-snapshot` command surface (record tracking, not the copy engine).
- **SigmaOS-rollback** — *policy/orchestration* for pre-update snapshots and
  restore-on-failure.
