# Dependency notices

Personal noncommercial research build. No project redistribution license
has been selected. No warranty, certification or real-time guarantee.

Cargo.toml declares no external application crates. Rust's standard library
and its bundled dependencies are built from rust-src. See the matching
COPYRIGHT-library.html included in the binary package for Rust copyright
and license notices, including MIT and Apache-2.0 terms.

The native adapter uses the locally licensed QNX SDP. QNX system libraries,
the target loader, SDK files and headers are not included. The guest supplies
libc.so.6, libsocket.so.4 and libgcc_s.so.1. Use your licensed environment
and review the applicable terms before distributing any binaries.
