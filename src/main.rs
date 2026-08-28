use consnake::types::{Mode, Skin, Speed};
use consnake::{run_with, LaunchOpts};

fn main() {
    if std::env::args().any(|a| a == "-h" || a == "--help") {
        print_help();
        return;
    }
    match parse_args() {
        Ok(cli) => {
            let opts = LaunchOpts {
                skip_boot: cli.skip_boot,
                mode: cli.mode,
                skin: cli.skin,
                speed: cli.speed,
            };
            if let Err(e) = run_with(opts) {
                eprintln!("consnake: {e}");
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("consnake: {e}");
            eprintln!("try 'consnake --help'");
            std::process::exit(2);
        }
    }
}

struct Cli {
    skip_boot: bool,
    mode: Option<Mode>,
    skin: Option<Skin>,
    speed: Option<Speed>,
}

fn parse_args() -> Result<Cli, String> {
    let mut cli = Cli {
        skip_boot: false,
        mode: None,
        skin: None,
        speed: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--skip-boot" => cli.skip_boot = true,
            "--mode" => {
                let v = args
                    .next()
                    .ok_or_else(|| "missing value for --mode".to_string())?;
                cli.mode = Some(parse_mode(&v)?);
            }
            "--skin" => {
                let v = args
                    .next()
                    .ok_or_else(|| "missing value for --skin".to_string())?;
                cli.skin = Some(parse_skin(&v)?);
            }
            "--speed" => {
                let v = args
                    .next()
                    .ok_or_else(|| "missing value for --speed".to_string())?;
                cli.speed = Some(parse_speed(&v)?);
            }
            "--" => {}
            other => {
                if let Some(v) = other.strip_prefix("--mode=") {
                    cli.mode = Some(parse_mode(v)?);
                } else if let Some(v) = other.strip_prefix("--skin=") {
                    cli.skin = Some(parse_skin(v)?);
                } else if let Some(v) = other.strip_prefix("--speed=") {
                    cli.speed = Some(parse_speed(v)?);
                } else {
                    return Err(format!("unknown argument: {other}"));
                }
            }
        }
    }
    Ok(cli)
}

fn parse_mode(s: &str) -> Result<Mode, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "classic" => Ok(Mode::Classic),
        "firewall" => Ok(Mode::Firewall),
        "heist" => Ok(Mode::Heist),
        "overload" => Ok(Mode::Overload),
        other => Err(format!(
            "unknown mode '{other}' (classic|firewall|heist|overload)"
        )),
    }
}

fn parse_skin(s: &str) -> Result<Skin, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "cyanwire" => Ok(Skin::Cyanwire),
        "venom" => Ok(Skin::Venom),
        "matrix" => Ok(Skin::Matrix),
        "solar" => Ok(Skin::Solar),
        "ghost" => Ok(Skin::Ghost),
        other => Err(format!(
            "unknown skin '{other}' (cyanwire|venom|matrix|solar|ghost)"
        )),
    }
}

fn parse_speed(s: &str) -> Result<Speed, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "chill" => Ok(Speed::Chill),
        "normal" => Ok(Speed::Normal),
        "insane" => Ok(Speed::Insane),
        other => Err(format!("unknown speed '{other}' (chill|normal|insane)")),
    }
}

fn print_help() {
    println!(
        "\
CONSNAKE — cyberpunk snake for the terminal
breach the grid. eat the packets. don't get caught.

Usage:
  consnake [options]

Options:
  --skip-boot                 skip the BIOS boot sequence
  --mode <mode>               classic | firewall | heist | overload
  --skin <skin>               cyanwire | venom | matrix | solar | ghost
  --speed <speed>             chill | normal | insane
  -h, --help                  show this help

Defaults come from ~/.consnake/config.json (or built-in classic / cyanwire / normal).
Needs a truecolor terminal, 64×20 or larger.
Plays GRID BREACH through the default audio device (M mutes).

Jack in. Don't get packet-sniffed."
    );
}
