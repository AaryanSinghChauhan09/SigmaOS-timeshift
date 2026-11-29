# SigmaOS-timeshift

System restore and snapshot management. Inspired by Arch Linux `timeshift`.

## Overview

`sigmaos-timeshift` manages system snapshots for rollback and recovery. It provides a simple interface to create, list, restore, and delete system snapshots.

## Features

- **Snapshot creation**: Create system snapshots with metadata
- **Snapshot listing**: View all available snapshots with details
- **System restore**: Restore system to a previous snapshot
- **Snapshot deletion**: Remove old snapshots to save space
- **Configuration**: Customize snapshot schedule and retention
- **Metadata tracking**: Store snapshot information and descriptions

## Installation

```bash
./tools-sigmaos.sh install
```

## Usage

```bash
# Create a snapshot
sigmaos-timeshift create "Before major update"

# List all snapshots
sigmaos-timeshift list

# Restore to a snapshot
sigmaos-timeshift restore snapshot_2024-01-15_10-30-00

# Delete a snapshot
sigmaos-timeshift delete snapshot_2024-01-15_10-30-00

# Show snapshot info
sigmaos-timeshift info snapshot_2024-01-15_10-30-00

# Configure settings
sigmaos-timeshift config
```

## Commands

| Command | Description |
|---------|-------------|
| `create` | Create a new system snapshot |
| `list` | List available snapshots |
| `restore` | Restore system to a snapshot |
| `delete` | Delete a snapshot |
| `info` | Show snapshot information |
| `config` | Configure snapshot settings |

## Configuration

Snapshots are stored in `/var/lib/sigmaos/snapshots/` with the following structure:

```
snapshot_YYYY-MM-DD_HH-MM-SS/
├── info.txt          # Snapshot metadata
├── metadata.json     # JSON metadata
├── etc/              # /etc backup
├── boot/             # /boot backup
└── usr/lib/modules/  # Kernel modules backup
```

## See Also

- [SigmaOS-snapshot](https://github.com/AaryanSinghChauhan09/SigmaOS-snapshot) - Btrfs snapshot tool
- [SigmaOS-generations](https://github.com/AaryanSinghChauhan09/SigmaOS-generations) - System generations
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) - System update manager
