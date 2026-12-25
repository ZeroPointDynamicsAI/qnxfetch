# Ubuntu build

Tested on x86_64 Ubuntu 24.04 with QNX SDP 8.0, qcc 12.2 and Rust 1.97.1.
Use matching rust-src, rust-docs (for packaging), Cargo, GNU tar and coreutils.
Use only trusted sources. The stable build is experimental and needs the
vendored dependency directory shipped in this rust-src component.

```bash
source ~/qnx800/qnxsdp-env.sh
qcc -V
rustc --print target-list | grep x86_64-pc-nto-qnx800
cargo fmt --check
cargo test --offline
cargo clippy --offline --all-targets -- -D warnings
./scripts/package.sh
(cd dist && sha256sum -c SHA256SUMS)
```

The script sources the SDP locally, selects the target explicitly and
scopes RUSTC_BOOTSTRAP=1 to cargo build -Zbuild-std=std,panic_abort.
Host tests use the host toolchain. The QNX Rust standard library is built
from source. No global Cargo configuration or default target is required.
Use ./scripts/build-qnx.sh for just the stripped executable. Packaging
writes dist/ and recreates the versioned archives. See INSTALL.md.
