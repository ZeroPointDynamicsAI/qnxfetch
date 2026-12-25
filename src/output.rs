use crate::{Options, Snapshot};
use std::fmt::Write;

pub enum Value {
    Number(u64),
    Strings(Vec<String>),
    Null,
}
fn quote(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
}
impl Snapshot {
    pub fn metric(&mut self, key: &str, n: Option<u64>) {
        if self.2 {
            return;
        }
        self.1
            .insert(key.into(), n.map_or(Value::Null, Value::Number));
    }
    pub fn number(&mut self, key: &str, n: Option<u64>) {
        self.add(key, n.map(|x| x.to_string()).unwrap_or_default());
        self.metric(key, n);
    }
    pub fn interface(&mut self, name: String, ips: Vec<String>) {
        let key = format!("Interface {name}");
        self.add(&key, ips.join(", "));
        if !self.2 {
            self.1.insert(key, Value::Strings(ips));
        }
    }
    pub fn json(&self, o: &Options) -> String {
        let mut out = format!(
            "{{\"schema_version\":1,\"mode\":\"{}\",\"privacy\":{},\"fields\":{{",
            format!("{:?}", o.mode).to_ascii_lowercase(),
            o.privacy
        );
        let mut comma = false;
        for (k, v) in &self.0 {
            if self.1.contains_key(k) {
                continue;
            }
            if comma {
                out.push(',');
            }
            comma = true;
            quote(&mut out, k);
            out.push(':');
            if v == "N/A" {
                out.push_str("null");
            } else {
                quote(&mut out, v);
            }
        }
        for (k, v) in &self.1 {
            if comma {
                out.push(',');
            }
            comma = true;
            quote(&mut out, k);
            out.push(':');
            match v {
                Value::Number(n) => write!(out, "{n}").unwrap(),
                Value::Null => out.push_str("null"),
                Value::Strings(a) => {
                    out.push('[');
                    for (i, s) in a.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        quote(&mut out, s);
                    }
                    out.push(']');
                }
            }
        }
        out.push_str("}}\n");
        out
    }
}
#[cfg(test)]
#[test]
fn escapes() {
    let mut s = Snapshot::default();
    s.add("test", "quote\" slash\\\x1b\n");
    s.number("Threads", None);
    s.number("CPUs", Some(2));
    s.interface("a".into(), vec!["::1".into()]);
    let json = s.json(&Options::default());
    assert!(!json.contains('\x1b'));
    assert!(json.contains(r#""test":"quote\" slash\\""#));
    assert!(
        json.contains(r#""Threads":null"#)
            && json.contains(r#""CPUs":2"#)
            && json.contains(r#"["::1"]"#)
    );
}
