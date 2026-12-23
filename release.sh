#!/bin/bash
# Release the version in Cargo.toml: checks, tests, .deb, git tag, GitHub release.
#   ./release.sh               everything
#   ./release.sh --build-only  stop after building dist/*.deb
# Before running: bump the version, add a CHANGELOG.md section for it, commit.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"; export PATH="$HOME/.cargo/bin:$PATH"
die() { echo "STOP: $*" >&2; exit 1; }
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); TAG=v$V; DEB=dist/banana-calc_${V}_amd64.deb
NOTES=$(awk -v t="## $TAG " 'index($0,t)==1{on=1;next} /^## v/{on=0} on' CHANGELOG.md); [ -n "$NOTES" ] || die "no CHANGELOG.md section for $TAG"
if [ "${1:-}" != --build-only ]; then
  [ "$(git branch --show-current)" = main ] || die "not on main"
  [ -z "$(git status --porcelain)" ] || die "uncommitted changes"
  ! git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || die "$TAG already exists: bump the version"
fi
CHECK=$HOME/.openclaw/workspace/skills/github-publish/private-check.sh
[ ! -x "$CHECK" ] || "$CHECK" . || die "private details found"
cargo test --release --locked
# Keep this computer's folder names out of the program
RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --locked --target-dir target/dist
P=$(mktemp -d); trap 'rm -rf "$P"' EXIT; chmod 755 "$P"
install -Dm755 target/dist/release/banana-calc "$P/usr/bin/banana-calc"
install -Dm644 README.md "$P/usr/share/doc/banana-calc/README.md"
! grep -qF "$HOME" "$P/usr/bin/banana-calc" || die "the program contains $HOME"
mkdir -p "$P/DEBIAN" dist
printf 'Package: banana-calc\nVersion: %s\nSection: games\nPriority: optional\nArchitecture: amd64\nDepends: libc6\nMaintainer: %s <%s>\nDescription: Banana Calc - the calculator that eats bananas\n' \
  "$V" "$(git config user.name)" "$(git config user.email)" > "$P/DEBIAN/control"
dpkg-deb --root-owner-group --build "$P" "$DEB"
[ "$(stat -c %s "$DEB")" -gt 1000000 ] || die ".deb is too small, build interrupted?"
(cd dist && sha256sum "$(basename "$DEB")" > "$(basename "$DEB").sha256")
[ "${1:-}" != --build-only ] || { echo "built $DEB"; exit 0; }
git tag -a "$TAG" -m "Banana Calc $V"
git push origin main "$TAG"
gh release create "$TAG" "$DEB" "$DEB.sha256" --title "Banana Calc $V" --notes "$NOTES" --verify-tag
