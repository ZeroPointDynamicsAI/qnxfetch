#!/bin/ksh
set -eu
[ "$#" -le 1 ] || exit 2
dest=${1:-/data/qnxfetch-0.1.0}
case "$dest" in /*) ;; *) exit 2 ;; esac
[ ! -L "$dest" ] || exit 1
# Only remove files matching the original package.
cmp qnxfetch "$dest/qnxfetch"
cmp COPYRIGHT-library.html "$dest/COPYRIGHT-library.html"
rm "$dest/qnxfetch" "$dest/COPYRIGHT-library.html"
rmdir "$dest"
