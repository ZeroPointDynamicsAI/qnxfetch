# qnxfetch on QNX OS 8.0

qnxfetch is a native, read-only system information utility for QNX OS 8.0 on x86_64. It takes a single snapshot and exits. Use it at a Korn shell prompt to check a new VM, compare two boots, or investigate which threads are waiting for messages.

[Source and build instructions](https://github.com/ZeroPointDynamicsAI/qnxfetch) · [Installation](https://github.com/ZeroPointDynamicsAI/qnxfetch/blob/main/docs/INSTALL.md) · [QNX interfaces](https://github.com/ZeroPointDynamicsAI/qnxfetch/blob/main/docs/QNX-API.md)

## Start with a snapshot

Run `qnxfetch` for a two-column display with a QNX logo. On a serial console try `qnxfetch --ascii`. Narrow terminals automatically hide the logo. Use `--plain` for a support log.

| Question | Command |
| --- | --- |
| What processor does the guest see? | `qnxfetch --cpu` |
| How many pages are available for new allocations? | `qnxfetch --memory` |
| Which IPv4 and IPv6 addresses are assigned locally? | `qnxfetch --network` |
| Which threads are waiting for IPC? | `qnxfetch --ipc` |
| How are priorities and scheduling policies distributed? | `qnxfetch --rt` |
| Which process manager and filesystem providers are visible? | `qnxfetch --full` |

Choose one collection mode. Standard mode skips the detailed per-thread scan. Run diagnostics on demand, especially on latency-sensitive systems.

## Read an IPC snapshot

An excerpt from a QNX 8.0 x86_64 QEMU test guest running version 0.1.0:

```text
Visible processes  17
Threads            109
Thread coverage    All visible
Connection IDs     203
COID coverage      17/17 processes
Channels           32
Channel coverage   17/17 processes
States sampled     109
SEND               0
RECEIVE            58
REPLY              1
MUTEX              0
CONDVAR            6
```

Here 58 threads were waiting to receive messages. An idle server routinely waits in RECEIVE. A client can wait in SEND for a receiver or in REPLY for a response. MUTEX and CONDVAR describe synchronization waits. These five categories cover only some thread states.

If a client appears stalled, compare snapshots during the affected workload and inspect the relevant processes with native QNX tools. A snapshot alone cannot establish deadlock, missed deadlines, or real-time performance. IRQ attachments count registrations. Instrumentation support tells you whether the kernel supports instrumentation, not whether tracing is active.

## Check coverage before comparing machines

Under a restricted user, the kernel may allow enumeration of processes while denying thread details. Check coverage alongside each count. Missing measurements can appear as `N/A`, JSON `null`, or an omitted field. A zero means a measured count of zero within the reported coverage. Processes can start or exit during collection.

Compare the basic fields with `uname -a`, `pidin info`, and `df -h`. For memory, qnxfetch multiplies QNX allocator page counts by the runtime page size. Used memory is the difference between total allocator memory and memory available for new allocations. Multiple paths can refer to the same filesystem.

## Export a report

```sh
qnxfetch --full --privacy --json > snapshot.json
```

The JSON object contains `schema_version`, `mode`, `privacy`, and `fields`. For calculations use numeric keys such as `memory_total_bytes`, `memory_available_bytes`, and `uptime_seconds`. JSON contains no terminal styling.

Privacy mode omits user, hostname, shell, terminal, network identifiers and detailed mount discovery. Review reports before sharing because hardware, build, timing and resource information remain visible.

## Build and install

Use a licensed QNX SDP 8.0 development environment. The tested Ubuntu build uses Rust 1.97.1 with matching rust-src and rust-docs. The offline build uses an experimental compiler override scoped to Cargo. Review [BUILD.md](https://github.com/ZeroPointDynamicsAI/qnxfetch/blob/main/docs/BUILD.md) before building.

```sh
git clone https://github.com/ZeroPointDynamicsAI/qnxfetch.git
cd qnxfetch
./scripts/package.sh
(cd dist && sha256sum -c SHA256SUMS)
```

Transfer the resulting target tar to a private staging directory on QNX. Extract it there and run `ksh install.sh` inside the extracted directory. The default installation path is `/data/qnxfetch-0.1.0`. Supply a fresh absolute path under a writable directory if needed. Keep the tar for removal with `ksh uninstall.sh`.

Version 0.1.0 was tested in QEMU on x86_64. Other architectures and QNX releases remain unverified. The repository does not include proprietary SDK headers, runtime libraries, system images or license material.
