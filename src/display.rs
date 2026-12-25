use crate::{Snapshot, logo};
use std::fmt::Write;

use crate::Options;
pub struct Screen {
    pub cols: usize,
    pub tty: bool,
    pub utf8: bool,
    pub no_color: bool,
}
#[cfg(target_os = "nto")]
impl Screen {
    pub fn detect() -> Self {
        use std::{env, io::IsTerminal};
        let term = env::var("TERM").unwrap_or_default().to_ascii_lowercase();
        let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
            .into_iter()
            .filter_map(|k| env::var(k).ok())
            .find(|s| !s.is_empty())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let cols = match crate::platform::width() {
            0 => env::var("COLUMNS")
                .ok()
                .and_then(|v| v.parse().ok())
                .filter(|v| *v > 0)
                .unwrap_or(80),
            n => n,
        };
        Self {
            cols,
            tty: std::io::stdout().is_terminal()
                && !matches!(term.as_str(), "dumb" | "unknown" | ""),
            utf8: !term.starts_with("qansi")
                && (locale.contains("utf-8") || locale.contains("utf8")),
            no_color: env::var_os("NO_COLOR").is_some(),
        }
    }
}

fn paint(out: &mut String, code: &str, text: &str) {
    if !code.is_empty() {
        out.push_str(code);
    }
    out.push_str(text);
    if !code.is_empty() {
        out.push_str("\x1b[0m");
    }
}

// Count non-ASCII data conservatively as two cells. Logo glyphs occupy one.
fn cells(c: char) -> usize {
    if c.is_ascii() { 1 } else { 2 }
}
fn split(s: &str, width: usize) -> (&str, &str) {
    let mut size = 0;
    let mut space = None;
    for (i, c) in s.char_indices() {
        size += cells(c);
        if size > width {
            if let Some((head, tail)) = s.split_once(" (")
                && head.chars().map(cells).sum::<usize>() <= width
                && tail.chars().map(cells).sum::<usize>() < width
            {
                return (head, &s[head.len() + 1..]);
            }
            let end = space.unwrap_or(i);
            let end = if end == 0 { c.len_utf8() } else { end };
            return (&s[..end], s[end..].trim_start());
        }
        if c == ' ' && i > 0 {
            space = Some(i);
        }
    }
    (s, "")
}

pub fn render(s: &Snapshot, o: &Options, t: Screen) -> String {
    let styled = t.tty && !o.plain;
    let color = styled && !o.no_color && !t.no_color;
    let ascii = o.ascii || !t.utf8;
    let width = if t.tty {
        t.cols.clamp(1, 4096)
    } else {
        usize::MAX
    };
    let art = if !styled || o.no_logo || width < 76 {
        &[][..]
    } else if ascii {
        logo::ASCII
    } else {
        logo::BLOCK
    };
    let margin = art.iter().map(|r| r.chars().count() + 3).max().unwrap_or(0);
    let room = width - margin;
    let (blue, cyan, white) = if color {
        ("\x1b[1;34m", "\x1b[1;36m", "\x1b[37m")
    } else {
        ("", "", "")
    };
    let mut out = String::with_capacity(2048);
    let mut row = 0;
    let mut prefix = |out: &mut String| {
        let line = art.get(row).copied().unwrap_or("");
        paint(out, if row < 3 { blue } else { cyan }, line);
        for _ in line.chars().count()..margin {
            out.push(' ');
        }
        row += 1;
    };
    let get = |key: &str| s.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    let identity = if styled {
        get("User")
            .zip(get("Hostname"))
            .filter(|(a, b)| a.chars().chain(b.chars()).map(cells).sum::<usize>() < room)
    } else {
        None
    };
    if let Some((user, host)) = identity {
        prefix(&mut out);
        paint(&mut out, cyan, user);
        paint(&mut out, blue, "@");
        paint(&mut out, white, host);
        out.push('\n');
        prefix(&mut out);
        paint(&mut out, blue, &"-".repeat(room.min(28)));
        out.push('\n');
    }
    for (k, v) in &s.0 {
        if identity.is_some() && matches!(k.as_str(), "User" | "Hostname") {
            continue;
        }
        let label = k.as_str();
        let len = label.chars().map(cells).sum::<usize>();
        let indent = if room >= 36 && len <= 18 { 19 } else { 0 };
        let mut key = label;
        while !key.is_empty() {
            prefix(&mut out);
            let (part, rest) = split(key, room);
            paint(&mut out, cyan, part);
            key = rest;
            if indent == 0 {
                out.push('\n');
            }
        }
        if indent != 0 {
            out.push_str(&" ".repeat(indent - len));
        }
        let mut value = v.as_str();
        let mut first = true;
        while !value.is_empty() {
            if !first || indent == 0 {
                prefix(&mut out);
                out.push_str(&" ".repeat(indent));
            }
            let (part, rest) = split(value, room - indent);
            paint(&mut out, white, part);
            out.push('\n');
            value = rest;
            first = false;
        }
    }
    while row < art.len() {
        let line = art[row];
        paint(&mut out, blue, line);
        out.push('\n');
        row += 1;
    }
    if color && room >= 16 {
        out.push('\n');
        out.push_str(&" ".repeat(margin));
        for bg in 40..48 {
            write!(out, "\x1b[{bg}m  ").unwrap();
        }
        out.push_str("\x1b[0m\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn screen(cols: usize) -> Screen {
        Screen {
            cols,
            tty: true,
            utf8: true,
            no_color: false,
        }
    }
    fn data() -> Snapshot {
        let mut s = Snapshot::default();
        s.add("User", "mark");
        s.add("Hostname", "demo");
        s.add(
            "Interface vtnet0",
            "fe80::5054:ff:fe12:3456, 169.254.62.131",
        );
        s.add("Memory", "151.9 / 1023.5 MiB (871.6 MiB available)");
        s
    }
    #[test]
    fn widths() {
        assert_eq!(
            split("57.0 / 76.4 MiB (19.4 MiB free)", 30),
            ("57.0 / 76.4 MiB", "(19.4 MiB free)")
        );
        for cols in 1..=120 {
            let out = render(
                &data(),
                &Options {
                    no_color: true,
                    ..Default::default()
                },
                screen(cols),
            );
            assert!(!out.contains('\x1b'));
            assert!(
                out.lines().all(|l| l.chars().count() <= cols),
                "{cols}: {out}"
            );
            assert_eq!(out.contains('█'), cols >= 76);
            assert!(
                out.split_whitespace()
                    .collect::<String>()
                    .contains("fe80::5054:ff:fe12:3456")
            );
        }
    }
    #[test]
    fn colors() {
        let out = render(&data(), &Options::default(), screen(90));
        assert!(
            out.contains("\x1b[1;36m") && out.contains("\x1b[47m") && out.ends_with("\x1b[0m\n")
        );
        let out = render(
            &data(),
            &Options::default(),
            Screen {
                no_color: true,
                ..screen(90)
            },
        );
        assert!(out.contains("mark@demo") && !out.contains('\x1b'));
    }
    #[test]
    fn modes() {
        for (ascii, utf8) in [(true, true), (false, false)] {
            let out = render(
                &data(),
                &Options {
                    ascii,
                    ..Default::default()
                },
                Screen { utf8, ..screen(80) },
            );
            assert!(out.is_ascii() && out.contains("######"));
        }
        let out = render(
            &data(),
            &Options {
                plain: true,
                ..Default::default()
            },
            screen(80),
        );
        assert!(!out.contains('\x1b') && !out.contains('█') && out.contains("Hostname"));
        let out = render(
            &data(),
            &Options {
                no_logo: true,
                ..Default::default()
            },
            screen(80),
        );
        assert!(!out.contains('█') && out.contains('\x1b'));
    }
}
