# Troubleshooting

- Missing qcc or headers — check QNX_SDP and source qnxsdp-env.sh in Bash.
- Missing Rust target or vendor files — compare rustc and rust-src against
  BUILD.md. rustup target add alone cannot supply this build.
- Cannot execute — check permissions, CPU architecture, filesystem execute
  policy and the loader and libraries listed in INSTALL.md. Use the licensed
  guest runtime. Do not copy SDK files into the package.
- Existing destination — use a fresh directory or the matching old uninstall
  script. A failed cmp means files differ. Inspect them before removal.
- Missing values — check process visibility and network stack availability.
  Partial results are expected on restricted accounts. Compare snapshots
  close together with uname -a, pidin info, pidin irqs and df -h.
- Broken characters — use --ascii or --plain. If ioctl reports no width,
  export COLUMNS in the guest shell. JSON and redirected output omit ANSI.
- Startup faults — the isolated test image also printed a memory fault near
  sshd startup before application execution. Its cause remains unverified.
  Check the guest separately before relying on SCP or service availability.
