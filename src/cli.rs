#[derive(Default, PartialEq, Eq, Debug, Clone, Copy)]
pub enum Mode {
    #[default]
    Standard,
    Full,
    Cpu,
    Memory,
    Network,
    Rt,
    Ipc,
}
#[derive(Default)]
pub struct Options {
    pub ascii: bool,
    pub no_color: bool,
    pub no_logo: bool,
    pub plain: bool,
    pub json: bool,
    pub privacy: bool,
    pub mode: Mode,
}
impl Options {
    fn flag(&mut self, arg: &str) -> Result<(), &'static str> {
        use Mode::*;
        let m = match arg {
            "--ascii" => {
                self.ascii = true;
                return Ok(());
            }
            "--no-color" => {
                self.no_color = true;
                return Ok(());
            }
            "--no-logo" => {
                self.no_logo = true;
                return Ok(());
            }
            "--plain" => {
                self.plain = true;
                return Ok(());
            }
            "--json" => {
                self.json = true;
                return Ok(());
            }
            "--privacy" => {
                self.privacy = true;
                return Ok(());
            }
            "--cpu" => Cpu,
            "--network" => Network,
            "--memory" => Memory,
            "--full" => Full,
            "--rt" => Rt,
            "--ipc" => Ipc,
            _ => return Err("Unknown option"),
        };
        if self.mode != Standard && self.mode != m {
            return Err("Choose only one collection mode");
        }
        self.mode = m;
        Ok(())
    }
}
pub fn options() -> Option<Options> {
    let mut o = Options::default();
    for arg in std::env::args_os().skip(1) {
        match arg.to_str().unwrap_or_default() {
            "--version" => {
                println!(
                    "qnxfetch {} ({})",
                    env!("CARGO_PKG_VERSION"),
                    std::env::consts::ARCH
                );
                return None;
            }
            "--help" => {
                println!(
                    "Usage: qnxfetch [MODE] [OPTIONS]
  --full      Standard snapshot plus diagnostics
  --cpu       Processor information
  --memory    Allocator and page counts
  --network   Local interfaces and addresses
  --rt        Scheduling, clock resolution and thread states
  --ipc       Channels and thread waits
  --privacy   Omit identity, terminal, shell and network details
  --json      Versioned JSON (overrides appearance)
  --plain     No logo or colors
  --ascii     ASCII logo
  --no-logo   Hide logo
  --no-color  Disable ANSI colors
  --help      Show usage
  --version   Show version"
                );
                return None;
            }
            a => {
                if let Err(msg) = o.flag(a) {
                    eprintln!("{msg}. See --help.");
                    std::process::exit(2)
                }
            }
        }
    }
    Some(o)
}
#[cfg(test)]
#[test]
fn flags() {
    let mut o = Options::default();
    for a in ["--json", "--cpu", "--privacy"] {
        o.flag(a).unwrap();
    }
    assert!(o.json && o.privacy && o.mode == Mode::Cpu);
    assert!(o.flag("--rt").is_err() && o.flag("--bad").is_err());
}
