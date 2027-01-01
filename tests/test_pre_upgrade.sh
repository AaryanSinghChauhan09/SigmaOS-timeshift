#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TOOL="$ROOT/sigmaos-timeshift"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

bash -n "$TOOL"

# 1) --dry-run succeeds without mutating filesystem
SIGMAOS_SNAPSHOT_DIR="$TMP/snaps" "$TOOL" pre-upgrade --dry-run --keep 2 | grep -q "dry-run"

# 2) SIGMAOS_TIMESHIFT_SKIP=1 skips cleanly
out=$(SIGMAOS_TIMESHIFT_SKIP=1 SIGMAOS_SNAPSHOT_DIR="$TMP/snaps" "$TOOL" pre-upgrade)
printf '%s' "$out" | grep -q "skipping"

# 3) invalid --keep fails fast
if "$TOOL" pre-upgrade --keep 0 >/dev/null 2>&1; then
    echo "FAIL: --keep 0 should be rejected" >&2
    exit 1
fi

# 4) real pre-upgrade creates snapshot and prunes beyond --keep 2
src="$TMP/src"
mkdir -p "$src"
echo "ok" > "$src/test.conf"
for i in 1 2 3; do
    SIGMAOS_SNAPSHOT_DIR="$TMP/snaps" SIGMAOS_SNAPSHOT_PATHS="$src" "$TOOL" pre-upgrade --keep 2 >/dev/null
    sleep 1
done
count=$(find "$TMP/snaps" -maxdepth 1 -type d -name 'snapshot_*' | wc -l)
if [ "$count" -ne 2 ]; then
    echo "FAIL: expected 2 snapshots after pruning, got $count" >&2
    exit 1
fi

echo "PASS: sigmaos-timeshift pre-upgrade tests passed"
