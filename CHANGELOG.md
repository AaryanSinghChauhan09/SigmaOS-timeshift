# Changelog

## Unreleased

### Added

- Add timeshift store CLI over MerkleSnapshotStorage engine (2026-12-08, `76967d1`)
- Implement real filesystem snapshot storage (2026-12-07, `c237449`)
- Add CONTRIBUTING.md (2026-12-02, `67b6084`)
- Add SECURITY.md (2026-12-02, `26a298e`)
- Add docs directory (2026-12-02, `d125e95`)
- Add CHANGELOG.md (2026-12-02, `f222018`)
- Implement real snapshot backup/restore (2026-11-29, `b75054b`)
- Add module(s) extracted from SigmaOS-system monolith (2026-11-21, `8a35ac4`)
- Add sigmasnapshot module (extracted from SigmaOS-system) (2026-11-21, `ba9e224`)
- Add sigmatimeshift module (extracted from SigmaOS-system) (2026-11-21, `4798b05`)
- Add .gitignore policy: *.md files moved to Wikis (2026-11-20, `de58fc6`)
- Add README and LICENSE (2026-11-16, `bf8d71d`)
- Implement timeshift component (plan archetype) (2026-11-08, `f95a092`)
- timeshift model (2026-11-07, `97a5fec`)
- timeshift model (2026-11-07, `8d31327`)

### Fixed

- enforce forbid(unsafe_code) with SPDX and replace dummy test with AAA tests (2026-12-19, `f82d4c8`)

### Changed

- remove fake-success restore_snapshot from metadata managers (2026-12-08, `bf52c94`)
- snapshot_schedule: size_bytes 0 = unmeasured instead of fabricated 10MB (2026-12-08, `0690200`)
- Standardize license metadata to GPL-3.0-or-later (2026-11-30, `ee2a90e`)
- Initial commit: SigmaOS-timeshift (2026-11-29, `092c4bb`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `c23044c`)
- remove 2 dead orphan modules (unreachable scaffold files) (2026-11-21, `fa71551`)
- drop stale SigmaOS-system dependency (monolith extracted) (2026-11-21, `d3d477e`)
- Initial wiki content for SigmaOS-SigmaOS-timeshift component (2026-11-20, `b3b225a`)
- Initial wiki content for SigmaOS-SigmaOS-timeshift component (2026-11-20, `576fa0d`)
