mod cli;
#[cfg(any(test, target_os = "nto"))]
use cli::Options;
use cli::options;
#[cfg(any(test, target_os = "nto"))]
mod display;
#[cfg(any(test, target_os = "nto"))]
mod logo;
#[cfg(any(test, target_os = "nto"))]
mod output;
#[cfg(target_os = "nto")]
mod platform;

#[cfg(any(test, target_os = "nto"))]
#[derive(Default)]
struct Snapshot(
    Vec<(String, String)>,
    std::collections::BTreeMap<String, output::Value>,
    bool, // Skip JSON-only values for terminal output.
);
#[cfg(any(test, target_os = "nto"))]
impl Snapshot {
    fn add(&mut self, k: impl Into<String>, v: impl Into<String>) {
        let clean = |v: String| v.chars().filter(|c| !c.is_control()).collect::<String>();
        let value = clean(v.into());
        self.0.push((
            clean(k.into()),
            if value.trim().is_empty() {
                "N/A".into()
            } else {
                value
            },
        ));
    }
}
#[cfg(any(test, target_os = "nto"))]
fn vm_pages(stats: &str) -> Option<(u64, u64)> {
    let field = |key: &str| {
        let token = stats
            .lines()
            .find_map(|line| line.strip_prefix(key))?
            .split_whitespace()
            .next()?;
        match token.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16).ok(),
            None => token.parse().ok(),
        }
    };
    Some((field("page_count=")?, field("vmem_avail=")?))
}
#[cfg(any(test, target_os = "nto"))]
fn usage(unit: u64, total: u64, free: u64, label: &str) -> Option<String> {
    if unit == 0 || total == 0 {
        return None;
    }
    let bytes = total.checked_mul(unit)?;
    let remaining = free.checked_mul(unit)?;
    let used = bytes.checked_sub(remaining)?;
    let mib = |n: u64| n as f64 / 1048576.;
    Some(format!(
        "{:.1} / {:.1} MiB ({:.1} MiB {label})",
        mib(used),
        mib(bytes),
        mib(remaining)
    ))
}
#[cfg(any(test, target_os = "nto"))]
fn elapsed(t: u64) -> String {
    format!(
        "{}d {:02}h {:02}m {:02}s",
        t / 86400,
        t / 3600 % 24,
        t / 60 % 60,
        t % 60
    )
}
#[cfg(any(test, target_os = "nto"))]
fn thread_summary(count: usize, n: u64, queried: usize, partial: bool) -> String {
    if queried == 0 {
        "N/A".into()
    } else if partial || queried < count {
        format!("{n} (partial, {queried}/{count} processes)")
    } else {
        n.to_string()
    }
}
fn main() {
    let Some(opts) = options() else {
        return;
    };
    #[cfg(target_os = "nto")]
    {
        use std::io::Write;
        let snapshot = platform::collect(&opts);
        let output = if opts.json {
            snapshot.json(&opts)
        } else {
            display::render(&snapshot, &opts, display::Screen::detect())
        };
        if std::io::stdout()
            .lock()
            .write_all(output.as_bytes())
            .is_err()
        {
            std::process::exit(1);
        }
    }
    #[cfg(not(target_os = "nto"))]
    {
        let _ = opts;
        eprintln!("System collection requires QNX.");
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vm_snapshot() {
        assert_eq!(
            vm_pages("vmem_avail=0x36794 (871.578MB)\npage_count=0x3ff80 (1023.500MB)"),
            Some((0x3ff80, 0x36794))
        );
        assert_eq!(vm_pages("page_count=10\npages_free=2"), None);
        assert_eq!(vm_pages("page_count=10\nvmem_avail=bad"), None);
    }
    #[test]
    fn memory() {
        assert_eq!(
            usage(4096, 512, 128, "available").unwrap(),
            "1.5 / 2.0 MiB (0.5 MiB available)"
        );
    }
    #[test]
    fn bad_samples() {
        for (u, t, f) in [(0, 1, 0), (1, 0, 0), (1, 2, 3), (4096, u64::MAX, 1)] {
            assert!(usage(u, t, f, "free").is_none());
        }
    }
    #[test]
    fn uptime() {
        assert_eq!(elapsed(90061), "1d 01h 01m 01s");
    }
    #[test]
    fn permissions() {
        assert_eq!(thread_summary(3, 0, 0, false), "N/A");
        assert!(thread_summary(3, 7, 2, false).contains("partial"));
        assert_eq!(thread_summary(3, 7, 3, false), "7");
    }
    #[test]
    fn mocked_output() {
        let mut s = Snapshot::default();
        s.add("CPU", "");
        s.add("Host", "dev\x1b\n");
        let out = display::render(
            &s,
            &Default::default(),
            display::Screen {
                cols: 80,
                tty: false,
                utf8: true,
                no_color: false,
            },
        );
        assert!(out.contains("N/A"));
        assert!(!out.contains('\x1b'));
        assert_eq!(out.lines().count(), 2);
    }
}
