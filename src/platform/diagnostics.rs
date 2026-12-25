use super::ffi;
use crate::Snapshot;
use std::{collections::BTreeSet, ffi::CString, fs, path::PathBuf};

pub fn kernel(s: &mut Snapshot) {
    let exe = fs::read_to_string("/proc/1/exefile").ok();
    let name = exe
        .as_deref()
        .and_then(|p| p.trim_end_matches('\0').rsplit('/').next())
        .filter(|n| n.starts_with("procnto"));
    s.add("Process manager", name.unwrap_or_default());
    s.add("Instrumentation", ffi::instrumentation());
    for (field, key) in ["Syspage bytes", "Syspage CPUs", "IRQ descriptors"]
        .iter()
        .enumerate()
    {
        s.number(key, ffi::syspage(field as i32));
    }
}

// QNX path manager entries encode node, PID, channel, handle and file type.
// Never descend through those entries into the attached resource itself.
pub fn mounts(s: &mut Snapshot) {
    let mut stack = vec![PathBuf::from("/proc/mount")];
    let mut owners = BTreeSet::new();
    let mut mounts = BTreeSet::new();
    let mut budget = 1024;
    let mut partial = false;
    'scan: while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            partial = true;
            continue;
        };
        for entry in entries {
            if budget == 0 {
                partial = true;
                break 'scan;
            }
            budget -= 1;
            let Ok(entry) = entry else {
                partial = true;
                continue;
            };
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.contains(',') {
                let mut parts = name.split(',');
                if let (Some("0"), Some(pid), Some(_), Some(_), Some(kind), None) = (
                    parts.next(),
                    parts.next(),
                    parts.next(),
                    parts.next(),
                    parts.next(),
                    parts.next(),
                ) && let Ok(pid) = pid.parse::<u32>()
                {
                    owners.insert(pid);
                    let path = dir.strip_prefix("/proc/mount").unwrap_or(&dir);
                    if kind == "0" && !path.starts_with("dev") && !path.starts_with("proc") {
                        mounts.insert(format!("/{}", path.display()));
                    }
                }
            } else if dir.components().count() < 12 {
                stack.push(entry.path());
            } else {
                partial = true;
            }
        }
    }
    let mut managers = BTreeSet::new();
    for pid in owners {
        if let Ok(path) = fs::read_to_string(format!("/proc/{pid}/exefile"))
            && let Some(name) = path.trim_end_matches('\0').rsplit('/').next()
            && !name.is_empty()
        {
            managers.insert(name.to_owned());
        } else {
            partial = true;
        }
    }
    s.add(
        "Resource managers",
        managers.into_iter().collect::<Vec<_>>().join(", "),
    );
    if mounts.len() > 64 {
        partial = true;
    }
    for path in mounts.into_iter().take(64) {
        if let Ok(c) = CString::new(path.as_bytes())
            && let Some(kind) = ffi::fstype(&c)
        {
            s.add(format!("FS {path}"), kind);
        } else {
            partial = true;
        }
    }
    if partial {
        s.add("Path scan", "Partial");
    }
}
