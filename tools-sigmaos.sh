#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# tools-sigmaos.sh - SigmaOS component interconnect tool

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMPONENT_NAME="sigmaos-timeshift"

usage() {
    cat <<EOF
Usage: $0 <command> [args...]

Commands:
  install     Install this component
  uninstall   Remove this component
  status      Show component status
  info        Show component information
  help        Show this help

Examples:
  $0 install
  $0 status
  $0 info
EOF
}

cmd_install() {
    echo "Installing $COMPONENT_NAME..."
    sudo install -m 755 "$SCRIPT_DIR/sigmaos-timeshift" /usr/local/bin/
    sudo mkdir -p /var/lib/sigmaos/snapshots
    echo "Installed $COMPONENT_NAME to /usr/local/bin/"
}

cmd_uninstall() {
    echo "Uninstalling $COMPONENT_NAME..."
    sudo rm -f /usr/local/bin/sigmaos-timeshift
    echo "Uninstalled $COMPONENT_NAME"
}

cmd_status() {
    if command -v sigmaos-timeshift >/dev/null 2>&1; then
        echo "$COMPONENT_NAME is installed"
        sigmaos-timeshift --help | head -5
    else
        echo "$COMPONENT_NAME is not installed"
    fi
}

cmd_info() {
    echo "Component: $COMPONENT_NAME"
    echo "Description: System restore and snapshot management"
    echo "Type: system_service"
    echo "Version: 0.1.0"
    echo "License: GPL-3.0-or-later"
}

main() {
    case "${1:-help}" in
        install)   cmd_install ;;
        uninstall) cmd_uninstall ;;
        status)    cmd_status ;;
        info)      cmd_info ;;
        help|--help|-h) usage ;;
        *) echo "Unknown command: $1" >&2; usage; exit 1 ;;
    esac
}

main "$@"
