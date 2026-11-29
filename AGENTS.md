# AGENTS — SigmaOS-timeshift

SigmaOS component: **SigmaOS-timeshift**.

Automated agents working on this component must:
- Maintain bash compatibility (POSIX sh where possible).
- Keep all code and documentation SigmaOS-native.
- Follow SOLID, DRY, KISS, YAGNI principles.
- Run `bash -n sigmaos-timeshift` to verify syntax before committing.
- Keep `COMPONENT.toml`, `README.md` (`## See Also`), and `tools-sigmaos.sh` up to date.

## Build & Test

```sh
bash -n sigmaos-timeshift
./sigmaos-timeshift --help
```

## Rules

- GPL-3.0-or-later license.
- No hardcoded secrets — env vars or secret manager only.
- Fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
