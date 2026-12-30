#!/usr/bin/env bash
# build-deb.sh — build sigmaos_timeshift and pack a Debian binary .deb.
#
# Pragmatic binary-package path for the SigmaOS Debian overlay:
# cargo produces the binary, dpkg-deb packs it.
#
# Usage: build-deb.sh [--debug] [--output=DIR]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROFILE="release"
OUT="${ROOT}/dist"
while [[ $# -gt 0 ]]; do
    case "$1" in
        --debug) PROFILE="debug" ;;
        --output=*) OUT="${1#--output=}" ;;
        --output) shift; OUT="${1:?--output requires an argument}" ;;
        -h|--help)
            echo "usage: build-deb.sh [--debug] [--output=DIR]"
            exit 0
            ;;
        *) echo "build-deb: unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

VERSION="$(sed -n '1s/.*(\([^)]*\)).*/\1/p' debian/changelog)"
if [[ -z "$VERSION" ]]; then
    echo "build-deb: cannot parse version from debian/changelog" >&2
    exit 1
fi

if command -v dpkg >/dev/null 2>&1; then
    ARCH="$(dpkg --print-architecture)"
else
    ARCH="$(uname -m)"
fi

cargo build --locked --profile "$PROFILE"

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "${STAGE}/DEBIAN" \
         "${STAGE}/usr/bin" \
         "${STAGE}/usr/share/doc/sigmaos-timeshift"
install -m 755 "target/${PROFILE}/sigmaos_timeshift" \
        "${STAGE}/usr/bin/sigmaos-timeshift"
install -m 644 debian/copyright \
        "${STAGE}/usr/share/doc/sigmaos-timeshift/copyright"

{
    printf '%s (%s) trixie-sigmaos; urgency=medium\n\n' "sigmaos-timeshift" "$VERSION"
    printf '  * Initial SigmaOS overlay packaging.\n\n'
    printf ' -- SigmaOS Contributors <sigmaos@users.noreply.github.com>  %s\n' \
        "$(date -u '+%a, %d %b %Y %H:%M:%S %z')"
} | gzip -9n > "${STAGE}/usr/share/doc/sigmaos-timeshift/changelog.Debian.gz"
gzip -9 -n -c debian/changelog \
    > "${STAGE}/usr/share/doc/sigmaos-timeshift/changelog.gz"

for f in "${STAGE}"/usr/bin/* "${STAGE}"/usr/sbin/* "${STAGE}"/usr/lib/*; do
    [ -f "$f" ] || continue
    if [ "$(head -c 4 "$f" 2>/dev/null | od -An -tx1 | tr -d ' \n')" = "7f454c46" ]; then
        strip --strip-unneeded "$f"
    fi
done

cat > "${STAGE}/DEBIAN/control" <<CTL
Package: sigmaos-timeshift
Version: ${VERSION}
Architecture: ${ARCH}
Maintainer: SigmaOS Contributors <sigmaos@users.noreply.github.com>
Section: utils
Priority: optional
Depends: libc6
Description: System snapshot and restore tool (rsync + Btrfs modes)
 SigmaOS-timeshift — SigmaOS system snapshot and rollback component.
CTL


# Minimal manpages — clears lintian no-manual-page. One page per shipped
# binary, section derived from the FHS directory (bin→1, sbin→8).
PKG_DESC="$(sed -n 's/^Description: //p' "${STAGE}/DEBIAN/control" | head -1)"
for _bindir in usr/bin usr/local/bin usr/sbin usr/local/sbin; do
    [ -d "${STAGE}/${_bindir}" ] || continue
    case "$_bindir" in *sbin*) _mansec=8 ;; *) _mansec=1 ;; esac
    mkdir -p "${STAGE}/usr/share/man/man${_mansec}"
    for _bin in "${STAGE}/${_bindir}"/*; do
        [ -f "$_bin" ] || continue
        _bname="$(basename "$_bin")"
        {
            printf '.TH %s %s\n' "$(echo "$_bname" | tr 'a-z' 'A-Z')" "$_mansec"
            printf '.SH NAME\n%s \\- %s\n' "$_bname" "$PKG_DESC"
            printf '.SH SYNOPSIS\n.B %s\n.RI [ options ]\n' "$_bname"
            printf '.SH DESCRIPTION\n%s\n' "$PKG_DESC"
        } | gzip -9n > "${STAGE}/usr/share/man/man${_mansec}/${_bname}.${_mansec}.gz"
    done
done
mkdir -p "$OUT"
DEB="${OUT}/sigmaos-timeshift_${VERSION}_${ARCH}.deb"
# Normalize permissions for lintian (non-standard-dir/file-perm warnings).
find "$STAGE" -type d -exec chmod 0755 {} +
find "$STAGE" -type f -exec chmod 0644 {} +
for _bindir in "$STAGE"/usr/bin "$STAGE"/usr/sbin "$STAGE"/usr/libexec "$STAGE"/usr/local/bin; do
    [ -d "$_bindir" ] && find "$_bindir" -type f -exec chmod 0755 {} +
done
dpkg-deb --build -Zxz --root-owner-group "$STAGE" "$DEB" >/dev/null
echo "$DEB"
