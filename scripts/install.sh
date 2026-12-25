#!/bin/ksh
# Run with ksh from the extracted package directory.
set -eu
fail() { echo "$*" >&2; exit 1; }
[ "$#" -le 1 ] || fail "Usage: ksh install.sh [new-absolute-directory]"
dest=${1:-/data/qnxfetch-0.1.0}
case "$dest" in /*) ;; *) fail "Use an absolute destination" ;; esac
[ "$(uname -s)" = QNX ] && [ "$(uname -p)" = x86_64 ] || fail "Requires QNX x86_64"
case "$(uname -r)" in 8.0|8.0.*) ;; *) fail "Requires QNX OS 8.0" ;; esac
[ "$(cksum < qnxfetch)" = "$(cat qnxfetch.cksum)" ] || fail "Binary checksum mismatch"
umask 022
mkdir "$dest" || fail "Choose a new directory in a writable, trusted parent"
cleanup() {
    rm -f "$dest/qnxfetch" "$dest/COPYRIGHT-library.html"
    rmdir "$dest" || :
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
cp COPYRIGHT-library.html "$dest/COPYRIGHT-library.html"
cp qnxfetch "$dest/qnxfetch"
cmp qnxfetch "$dest/qnxfetch"
chmod 755 "$dest/qnxfetch"
"$dest/qnxfetch" --version
trap - EXIT HUP INT TERM
echo "Installed $dest/qnxfetch"
