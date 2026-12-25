#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
scripts/build-qnx.sh
name=qnxfetch-0.1.0-qnx8-x86_64
mkdir -p dist
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
pkg=$temp/$name
mkdir "$pkg"
install -m 755 target/x86_64-pc-nto-qnx800/release/qnxfetch.stripped "$pkg/qnxfetch"
cksum < "$pkg/qnxfetch" > "$pkg/qnxfetch.cksum"
cp scripts/{install,uninstall}.sh docs/INSTALL.md NOTICE.md "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$pkg/"
chmod 644 "$pkg"/*.sh "$pkg"/*.md "$pkg"/*.html "$pkg"/*.cksum
tar --format=ustar --owner=0 --group=0 --mtime=@0 -cf "dist/$name.tar" -C "$temp" "$name"
tar --format=ustar --owner=0 --group=0 --mtime=@0 --sort=name --transform='s,^,qnxfetch-0.1.0/,' -czf dist/qnxfetch-0.1.0-source.tar.gz Cargo.toml Cargo.lock build.rs .gitignore README.md NOTICE.md CHANGELOG.md docs scripts src tests
(cd dist && sha256sum "$name.tar" qnxfetch-0.1.0-source.tar.gz > SHA256SUMS && sha256sum -c SHA256SUMS)
