#!/bin/sh
set -eu
cd "$(dirname "$0")/../dist"
[ "$#" -eq 2 ] || { echo 'Usage: deploy-qnx.sh user@guest /existing/private/staging-directory' >&2; exit 2; }
case "$1" in -*|*:*|'') exit 2 ;; esac
case "$2" in *[!a-zA-Z0-9_./-]*) exit 2 ;; /*) ;; *) exit 2 ;; esac
sha256sum -c SHA256SUMS
scp qnxfetch-0.1.0-qnx8-x86_64.tar "$1:$2/"
