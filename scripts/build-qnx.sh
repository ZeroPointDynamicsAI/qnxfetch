#!/usr/bin/env bash
set -e
cd "$(dirname "$0")/.."
. "${QNX_SDP:-$HOME/qnx800}/qnxsdp-env.sh"
target=x86_64-pc-nto-qnx800
vendor="$(rustc --print sysroot)/lib/rustlib/src/rust/library/vendor"
test -d "$vendor" || { echo 'Missing vendored rust-src dependencies' >&2; exit 1; }
# Experimental offline build on stable 1.97.1. Scope unstable features to Cargo's process tree.
RUSTC_BOOTSTRAP=1 cargo build --locked --offline --release -Zbuild-std=std,panic_abort \
    --target "$target" --config 'source.crates-io.replace-with="vendored"' \
    --config "source.vendored.directory=\"$vendor\""
out="target/$target/release"
ntox86_64-strip -o "$out/qnxfetch.stripped" "$out/qnxfetch"
