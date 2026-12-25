mod diagnostics;
mod ffi;
use crate::{Options, Snapshot, cli::Mode::*, elapsed, usage};
pub use ffi::width;
use std::{collections::BTreeMap, fs, io::Read, os::fd::AsFd};

fn memory(s: &mut Snapshot, detail: bool) {
    let mut buf = [0; 4096];
    // Read the entire QNX VM snapshot once, rejecting truncation.
    let pages = fs::File::open("/proc/vm/stats")
        .ok()
        .and_then(|mut f| f.read(&mut buf).ok())
        .filter(|n| *n < buf.len())
        .and_then(|n| std::str::from_utf8(&buf[..n]).ok())
        .and_then(crate::vm_pages);
    let unit = ffi::metric(1).filter(|n| *n > 0);
    let valid = pages.filter(|(t, a)| *t > 0 && a <= t);
    let total = valid.and_then(|(n, _)| n.checked_mul(unit?));
    let avail = valid.and_then(|(_, n)| n.checked_mul(unit?));
    let used = total.zip(avail).map(|(t, a)| t - a);
    s.add(
        "Memory",
        valid
            .and_then(|(t, a)| usage(unit?, t, a, "available"))
            .unwrap_or_default(),
    );
    for (key, v) in [
        ("memory_total_bytes", total),
        ("memory_available_bytes", avail),
        ("memory_used_bytes", used),
    ] {
        s.metric(key, v);
    }
    if detail {
        s.number("Page size (bytes)", unit);
        s.number("Allocator pages", valid.map(|p| p.0));
        s.number("Available pages", valid.map(|p| p.1));
    }
}

pub fn collect(o: &Options) -> Snapshot {
    let mut s = Snapshot(
        Vec::with_capacity(if o.mode == Full { 80 } else { 32 }),
        Default::default(),
        !o.json,
    );
    let full = o.mode == Full;
    let standard = matches!(o.mode, Standard | Full);
    if standard || o.mode == Cpu {
        for (key, value) in ffi::pairs(false, !standard, o.privacy) {
            if key == "CPU 0 speed" {
                s.metric(
                    "cpu0_mhz",
                    value.strip_suffix(" MHz").and_then(|n| n.parse().ok()),
                );
            }
            s.add(key, value);
        }
        s.number("Online CPUs", ffi::metric(0).filter(|n| *n > 0));
    }
    if standard {
        if !o.privacy {
            if let Some(pid) = ffi::metric(2)
                && let Ok(exe) = fs::read_to_string(format!("/proc/{pid}/exefile"))
                && let Some(shell) = exe.trim_end_matches('\0').rsplit('/').next()
                && matches!(shell, "sh" | "ksh" | "bash" | "zsh" | "dash" | "mksh")
            {
                s.add("Parent shell", shell);
            }
            for (key, var) in [("Terminal", "TERM"), ("Shell ($SHELL)", "SHELL")] {
                if let Ok(v) = std::env::var(var) {
                    s.add(key, v);
                }
            }
        }
        if let Some(t) = ffi::metric(4) {
            s.add("Uptime", elapsed(t));
            s.metric("uptime_seconds", Some(t));
        }
    }
    if standard || o.mode == Memory {
        memory(&mut s, full || o.mode == Memory);
    }
    if standard {
        for (label, path) in [
            ("Disk /", c"/"),
            ("Disk /system", c"/system"),
            ("Disk /data", c"/data"),
            ("Disk /boot", c"/boot"),
        ] {
            if let Some([size, total, free]) = ffi::disk(path)
                && let Some(value) = usage(size, total, free, "free")
            {
                s.add(label, value);
                s.metric(&format!("{label} total_bytes"), size.checked_mul(total));
                s.metric(&format!("{label} free_bytes"), size.checked_mul(free));
            }
        }
    }
    if standard || o.mode == Network {
        if o.privacy {
            s.add("Network", "Hidden");
        } else {
            let mut network = BTreeMap::<String, Vec<String>>::new();
            for (name, ip) in ffi::pairs(true, false, false) {
                let addresses = network.entry(name).or_default();
                if !ip.is_empty() && !addresses.contains(&ip) {
                    addresses.push(ip);
                }
            }
            if network.is_empty() {
                s.add("Network", "");
            }
            for (name, ips) in network {
                s.interface(name, ips);
            }
        }
    }
    if full || o.mode == Rt {
        diagnostics::kernel(&mut s);
    }
    if full && !o.privacy {
        diagnostics::mounts(&mut s);
    }
    if standard || matches!(o.mode, Rt | Ipc) {
        processes(&mut s, full || o.mode == Rt, full || o.mode == Ipc);
    }
    s
}

fn processes(s: &mut Snapshot, rt: bool, ipc: bool) {
    if rt {
        s.number("Clock res (ns)", ffi::metric(5));
    }
    let mut count = 0;
    let mut queried = 0;
    let mut threads = 0;
    let mut incomplete = false;
    let mut irq_count = 0;
    let mut irq_queries = 0;
    let mut connections = 0i32;
    let mut connected = 0;
    let mut capped = false;
    let mut channels = 0;
    let mut owners = 0;
    let mut sampled = 0u64;
    let mut states = BTreeMap::new();
    let mut policies = BTreeMap::new();
    let mut priorities = BTreeMap::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        s.add("Process scan", "");
        return;
    };
    for entry in entries {
        let Ok(entry) = entry else {
            incomplete = true;
            continue;
        };
        if !entry
            .file_name()
            .as_encoded_bytes()
            .iter()
            .all(u8::is_ascii_digit)
        {
            continue;
        }
        count += 1;
        if ipc
            && !capped
            && let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>()
        {
            match ffi::connections(pid, 16384 - connections) {
                -2 => capped = true,
                n if n >= 0 => {
                    connected += 1;
                    connections += n;
                }
                _ => {}
            }
        }
        let Ok(file) = fs::File::open(entry.path().join("ctl")) else {
            continue;
        };
        let fd = file.as_fd();
        if rt && let Some(n) = ffi::irqs(fd) {
            irq_queries += 1;
            irq_count += n;
        }
        if ipc && let Some(n) = ffi::channels(fd) {
            channels += n;
            owners += 1;
        }
        let Some(n) = ffi::threads(fd) else {
            continue;
        };
        queried += 1;
        threads += n;
        if !(rt || ipc) {
            continue;
        }
        let mut first = 1;
        // Bound the scan even if the observed process is continually creating threads.
        for _ in 0..n.min(16384 - sampled) {
            let Some([tid, state, policy, priority]) = ffi::status(fd, first) else {
                break;
            };
            sampled += 1;
            *states.entry(state).or_insert(0u64) += 1;
            if rt {
                *policies.entry(policy).or_insert(0u64) += 1;
                *priorities.entry(priority).or_insert(0u64) += 1;
            }
            let Some(next) = tid.checked_add(1) else {
                break;
            };
            first = next;
        }
    }
    s.number("Visible processes", (count > 0).then_some(count as u64));
    s.add(
        "Threads",
        crate::thread_summary(count, threads, queried, incomplete),
    );
    s.metric("Threads", (queried > 0).then_some(threads));
    s.metric("processes_queried", Some(queried as u64));
    let partial = incomplete || count == 0 || queried < count || (rt || ipc) && sampled != threads;
    if partial || rt || ipc {
        s.add(
            "Thread coverage",
            if partial { "Partial" } else { "All visible" },
        );
    }
    if rt {
        s.number("IRQ attachments", (irq_queries > 0).then_some(irq_count));
        s.add("IRQ coverage", format!("{irq_queries}/{count} processes"));
    }
    if ipc {
        s.number(
            "Connection IDs",
            (connected > 0).then_some(connections as u64),
        );
        s.add("COID coverage", format!("{connected}/{count} processes"));
        s.number("Channels", (owners > 0).then_some(channels));
        s.add("Channel coverage", format!("{owners}/{count} processes"));
    }
    if rt || ipc {
        s.number("States sampled", (sampled > 0).then_some(sampled));
        // QNX 8 sys/states.h and sched.h. Preserve unknown values numerically.
        for (state, name) in [
            (4, "SEND"),
            (5, "RECEIVE"),
            (6, "REPLY"),
            (13, "MUTEX"),
            (14, "CONDVAR"),
        ] {
            s.number(
                name,
                (sampled > 0).then(|| states.remove(&state).unwrap_or(0)),
            );
        }
        if rt {
            for (id, n) in states {
                let name = match id {
                    0 => "DEAD",
                    1 => "RUNNING",
                    2 => "READY",
                    3 => "STOPPED",
                    10 => "SIGSUSPEND",
                    11 => "SIGWAITINFO",
                    12 => "NANOSLEEP",
                    15 => "JOIN",
                    16 => "INTR",
                    17 => "SEM",
                    30 => "SEND_NOTIFY",
                    _ => "",
                };
                s.number(
                    &if name.is_empty() {
                        format!("State {id}")
                    } else {
                        name.to_owned()
                    },
                    Some(n),
                );
            }
            for (id, n) in policies {
                let key = match id {
                    1 => "FIFO".into(),
                    2 => "RR".into(),
                    3 => "OTHER".into(),
                    4 => "SPORADIC".into(),
                    8 => "HIGH_PRIORITY_IST".into(),
                    9 => "OFFLINING".into(),
                    _ => id.to_string(),
                };
                s.number(&format!("Policy {key}"), Some(n));
            }
            for (id, n) in priorities {
                s.number(&format!("Priority {id}"), Some(n));
            }
        }
        s.add(
            "Interpretation",
            "IPC waits can be normal. A snapshot cannot establish faults or deadline compliance.",
        );
    }
}
