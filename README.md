# qnxfetch

**QNX Software · QNX OS 8.0 · x86_64 · Rust**

qnxfetch displays a native QNX system snapshot in your terminal. Inspect memory, network interfaces, IPC waits and scheduling policies, or export a JSON report. The program runs once and exits.

![qnxfetch showing QNX 8.0 system information in an x86_64 KVM guest](docs/images/qnxfetch.png)

*Network addresses are hidden in this screenshot.*

[User guide](docs/qnxfetch.md) · [Build](docs/BUILD.md) · [Install](docs/INSTALL.md) · [Dependency notices](NOTICE.md)

```sh
qnxfetch
qnxfetch --ipc
qnxfetch --full --privacy --json
```

## Terminal output

Run qnxfetch in ksh. Use --ascii for the ASCII logo, --no-logo to hide it,
--no-color to suppress ANSI styling, or --plain for undecorated fields.
Use --help and --version for command information.

The logo needs 76 columns. QANSI and non-UTF-8 consoles use ASCII art.
Width comes from stdout TIOCGWINSZ, then COLUMNS, then 80. Set NO_COLOR
to disable colors. Pipes, files and dumb terminals get plain output.
Unicode data widths are estimated conservatively. The block logo assumes
single-cell box drawing characters.

## Installation package

See [installation](docs/INSTALL.md), [build](docs/BUILD.md),
[architecture](docs/ARCHITECTURE.md), [native interfaces](docs/QNX-API.md)
and [troubleshooting](docs/TROUBLESHOOTING.md). Run ./scripts/package.sh
to reproduce the archives. For a guest smoke test run ksh tests/guest.sh
with the executable path as its argument.

## Build on Ubuntu

Run `./scripts/build-qnx.sh` with Rust 1.97.1, matching rust-src and QNX
SDP 8.0 in `~/qnx800` (override with QNX_SDP). The SDK setup requires Bash
on the host. The executable runs directly under QNX ksh.

The experimental offline build uses RUSTC_BOOTSTRAP for one Cargo invocation
to enable -Zbuild-std on stable. This is unsupported and compiler-dependent.
Use only with trusted sources. The Cargo source override uses the dependencies
vendored with rust-src. Additional application dependencies may require
separate vendoring. No SDK files belong in this repository.

## Run

With a reachable SSH guest and a writable, executable /tmp, set QNX_GUEST
to the SSH destination and run on the host:

```sh
scp target/x86_64-pc-nto-qnx800/release/qnxfetch.stripped "$QNX_GUEST:/tmp/qnxfetch"
```

In the guest run `chmod 755 /tmp/qnxfetch && /tmp/qnxfetch`.
The loader is /usr/lib/ldqnx-64.so.2. Required libraries are libc.so.6,
libgcc_s.so.1 and libsocket.so.4.

## Collection and validation

Rust handles aggregation and rendering. The SDK compiles src/platform/native.c
to keep QNX structures and macros local to C. No runtime command parsing.
The CPU name and speed refer to the first syspage CPU. The hypervisor ID
is the guest-visible CPUID signature. The parent shell is shown only for
recognized immediate parents. Filesystem paths /, /data, /system and /boot
are sampled independently and can refer to the same filesystem.

Memory uses a single read of [QNX VM stats](https://qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.sys_arch/topic/vmstat.html).
Used means allocator pages minus pages available for new allocations,
multiplied by the system page size. Thread totals use read-only
DCMD_PROC_INFO on visible processes. A scan is not atomic.

Host checks: cargo fmt --check, cargo test --offline and
cargo clippy --offline --all-targets -- -D warnings.
Tested in a disposable QEMU TCG guest via serial and a second disk.
The packaged 0.1.0 build matched pidin info at 17 processes and 109
threads in one paired check. Restricted UID 65534 returned null for
inaccessible counters. All seven JSON modes were parsed with and without
privacy. Installation, duplicate rejection, bad checksum rejection and
removal passed on a disposable disk. Ten warm runs to /dev/null took
0.93 seconds together. Three separate timings each rounded to 0.10 s.
Cold startup, interactive latency, SCP and Proxmox remain unverified.

## Collection modes and JSON

Choose at most one of `--cpu`, `--memory`, `--network`, `--rt`, `--ipc`
or `--full`. The default avoids per-thread status and channel queries.
Invalid flags and conflicting modes return 2. Combine a mode with
`--privacy` to omit user, hostname, shell, terminal and network details.
Hardware, kernel build, clock and resource metrics remain visible.

```sh
qnxfetch --memory --json
qnxfetch --full --privacy --json
qnxfetch --ipc --plain
```

JSON takes precedence over styling. Schema 1 has an integer schema_version,
a lowercase mode, a privacy boolean and a fields object. Counts are numbers.
Interface keys map to address arrays. Unavailable counts are null or absent.
Use memory_total_bytes, memory_available_bytes, memory_used_bytes,
uptime_seconds and cpu0_mhz for calculations. Text summaries are for display.
Check Thread coverage and Channel coverage before interpreting counts.

Diagnostics use read-only DCMD_PROC_TIDSTATUS and DCMD_PROC_CHANNELS.
The scan follows returned thread IDs and caps successful status samples at
16,384 per invocation. Priority and policy values count sampled threads.
Unknown IDs retain their numbers. All visible means all observed processes
and expected threads were sampled, subject to races and OS visibility.
IPC blocking can be normal. A snapshot does not measure deadline compliance.
