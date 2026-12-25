# QNX OS 8 API notes

- uname, confstr, getpwuid_r, ttyname_r, localtime_r and strftime provide
  identity and clock fields. CLOCK_MONOTONIC supplies elapsed time.
  clock_getres returns nominal resolution, not measured scheduling latency.
- sys/syspage.h supplies CPU 0 metadata, logical CPU count, syspage bytes
  and intrinfo descriptor count. sysconf supplies online CPUs and page size.
  [VM counters](https://qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.sys_arch/topic/vmstat.html)
  are read once per snapshot using page_count and vmem_avail.
- getifaddrs and inet_ntop return local addresses. No DNS queries.
- statvfs supplies blocks and f_basetype. Full mode traverses the QNX
  /proc/mount registration tree, skipping comma-delimited attachment leaves.
  It resolves visible local owner PIDs through exefile. Resource managers
  are unique executable names, not a count of services. Type-zero paths
  outside /dev and /proc are filesystem candidates. Union paths may
  resolve to one visible provider. The scan is limited to 1024 entries,
  12 path components and 64 filesystem probes. Custom providers can block.
- /proc/1/exefile supplies the process-manager basename.
  [TraceEvent](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/t/traceevent.html)
  uses only _NTO_TRACE_QUERYSUPPORT. This reports instrumentation support,
  not whether tracing is currently recording.
- Read-only /proc/PID/ctl queries use DCMD_PROC_INFO and
  [DCMD_PROC_TIDSTATUS](https://qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.prog/topic/process_DCMD_PROC_TIDSTATUS.html).
  Returned IDs can skip departed threads. State and policy IDs come from
  sys/states.h and sched.h. Thread priorities are sampled effective values.
- [Channel](https://qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.prog/topic/process_DCMD_PROC_CHANNELS.html)
  and [IRQ](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.prog/topic/process_DCMD_PROC_IRQS.html)
  queries request counts only. IRQ attachments do not measure interrupt rates.
- [ConnectServerInfo_r](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/connectserverinfo.html)
  scans descriptor and side-channel ID ranges, skipping dead servers.
  Counts include distinct IDs referring to the same server. Only completed
  process scans contribute. The limit is 16384 live IDs. Check coverage
  for all counters. Observing the system can change the sample.

Use diagnostic modes on demand. Avoid polling latency-sensitive systems.
