# SigmaOS-timeshift — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Storage, Filesystems & Snapshots · **Maturity:** `Implemented`

## 1. Current State & Contract

- **Description:** System snapshot and restore tool using rsync-style and Btrfs snapshot modes for SigmaOS
- **Language / Scope:** `Rust` (7 source files, 2261 non-empty LOC, 2 test files)
- **Provides:** `system-snapshots`, `timeshift-engine`, `snapshot-retention`
- **Depends On:** None declared
- **Test Evidence:** Compiles and passes AAA unit tests

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-timeshift` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Btrfs/ZFS snapshots, Snapper/Timeshift, Nix store immutability, Linux VFS/io_uring.
- **Debian / Stable Baseline:** Debian `btrfs-progs` / `e2fsprogs` / `cryptsetup` LUKS2 FHS & initramfs integration
- **Cross-Distro Inspiration:** Linux Mint `timeshift` Btrfs/rsync pre-upgrade snapshot policy and `mintstick` safe USB flashing
- **Domain Engineering Rule:** Default destructive disk operations to `--dry-run`; use temp-file + fsync + rename for metadata.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Hardware and runtime integration

### Phase 2 — Open-Source OS Parity & Hardening
- Add AAA tests for snapshot metadata, rollback recovery, and corrupt-state handling.
- Verify integration with `90-sigmaos-snapshot.hook` and bootloader recovery entries.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
