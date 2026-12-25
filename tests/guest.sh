#!/bin/ksh
set -eu
q=${1:-/data/qnxfetch-0.1.0/qnxfetch}
"$q" --version
uname -a
pidin info
"$q" --ipc --plain
for mode in "" --cpu --memory --network --ipc --rt --full; do
    "$q" $mode --privacy --json
done
if "$q" --cpu --memory; then exit 1; else [ "$?" = 2 ]; fi
