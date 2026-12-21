//! `tuxsir`: read and change GameSir Cyclone 2 settings from the command line.

mod man;

use std::fs;
use std::io::{self, BufRead, Write as _};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use toml::Value;

use tuxsir_core::backup::Backup;
use tuxsir_core::device::{Hidraw, Pad};
use tuxsir_core::protocol::{self, Record};
use tuxsir_core::settings;
use tuxsir_core::{FileInfo, SettingsFile};

/// Read and change the settings stored on a GameSir Cyclone 2 controller.
///
/// Unofficial: not affiliated with or endorsed by GameSir. Works with the
/// controller connected by cable or the 2.4 GHz dongle, in XInput mode (green light).
#[derive(Parser)]
#[command(name = "tuxsir", version, about, long_about)]
pub struct Cli {
    /// Show what would change and the exact packets, but send no writes.
    /// (Reads still happen: they're needed to know what would change.)
    #[arg(long, global = true)]
    dry_run: bool,

    /// Don't ask for confirmation before writing.
    #[arg(short, long, global = true)]
    yes: bool,

    /// Print every packet sent to and received from the controller.
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Also allow changing settings whose meaning is only guessed (see PROTOCOL.md).
    #[arg(long, global = true)]
    allow_guessed: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show firmware version, active profile and how the controller is connected.
    Info,

    /// Save the controller's entire config (all profiles, shift layer, lights) to a file.
    Backup {
        /// Where to save it. Default: ~/Documents/TuxSir/backups/backup-DATE.toml
        file: Option<PathBuf>,
    },

    /// Put a backup back on the controller (only what differs is written).
    Restore {
        /// A file made by `tuxsir backup`.
        file: PathBuf,
    },

    /// Save one profile, the shift layer or the lights as a readable TOML file.
    Export {
        /// 1-4, shift or lights.
        target: String,
        /// Output file; `-` or nothing prints it.
        file: Option<PathBuf>,
    },

    /// Load a file made by `tuxsir export` (or edited by hand) onto the controller.
    Import {
        file: PathBuf,
        /// 1-4, shift or lights. Default: the active profile (or lights, for a lights file).
        target: Option<String>,
    },

    /// Show settings. With no PATH, shows everything in the profile.
    ///
    /// PATH is dotted, e.g. `left_stick.deadzone.initial`, `buttons.a.map`,
    /// `lights.slots.1.brightness`. Paths starting with `lights.` read the lights.
    Get {
        path: Option<String>,
        /// 1-4 or shift. Default: the active profile.
        #[arg(short, long)]
        profile: Option<String>,
    },

    /// Change one setting.
    ///
    /// VALUE is a number, true/false, a name (`mouse`, `lb`), a colour
    /// (`#ff8800`) or a list (`'["lb","rb"]'`). Use `none` to clear a button map.
    Set {
        path: String,
        value: String,
        /// 1-4 or shift. Default: the active profile.
        #[arg(short, long)]
        profile: Option<String>,
    },

    /// Show the active profile, or switch to another one (1-4).
    Profile { number: Option<u8> },

    /// List the button and key names usable in maps, macros and direction keys.
    Keys,

    /// Print the man page (roff) to stdout.
    #[command(hide = true)]
    Man,
}

// ------------------------------------------------------------------ helpers

struct Ctx {
    pad: Pad<Hidraw>,
    dry_run: bool,
    yes: bool,
    allow_guessed: bool,
    firmware: String,
    dongle_firmware: Option<String>,
}

fn open(cli: &Cli) -> Result<Ctx> {
    let mut hid = Hidraw::open()?;
    if cli.verbose {
        hid.log = Some(Box::new(|dir: &str, p: &[u8]| eprintln!("  {dir} {}", protocol::show(p))));
    }
    let mut pad = Pad::new(hid);
    let (firmware, dongle_firmware) = pad.firmware()?;
    let model = pad.t.model;
    if !model.tested(&firmware) {
        eprintln!("warning: firmware {firmware} hasn't been tested with TuxSir Redux (tested: {}). Reading is fine; writes will ask first.", model.tested_firmware.join(", "));
    }
    Ok(Ctx { pad, dry_run: cli.dry_run, yes: cli.yes, allow_guessed: cli.allow_guessed, firmware, dongle_firmware })
}

fn record(s: &str) -> Result<Record> {
    Record::parse(s).with_context(|| format!("'{s}' isn't a profile: use 1-4, shift or lights"))
}

fn profile_record(ctx: &mut Ctx, p: &Option<String>) -> Result<Record> {
    match p {
        Some(s) => {
            let r = record(s)?;
            if r == Record::Lights {
                bail!("use a path starting with `lights.` for the lights");
            }
            Ok(r)
        }
        None => Ok(Record::Profile(ctx.pad.active_profile()?)),
    }
}

fn data_dir() -> PathBuf {
    dirs::document_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from(".")).join("TuxSir")
}

fn backup_dir() -> PathBuf {
    data_dir().join("backups")
}

fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn show_value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn ask(question: &str) -> Result<bool> {
    eprint!("{question} [y/N] ");
    io::stderr().flush()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(matches!(line.trim(), "y" | "Y" | "yes" | "Yes"))
}

/// Read every record and save a full backup.
fn take_backup(ctx: &mut Ctx, file: &Path) -> Result<()> {
    let mut recs = Vec::new();
    for r in Record::all() {
        recs.push((r, ctx.pad.read(r)?));
    }
    let b = Backup::new(now(), ctx.firmware.clone(), &recs).from_pad(ctx.pad.t.identity(), None);
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(file, b.to_toml()).with_context(|| format!("saving {}", file.display()))?;
    eprintln!("Full backup saved to {}", file.display());
    Ok(())
}

/// Before the first ever write: make sure a full backup exists.
fn ensure_first_backup(ctx: &mut Ctx) -> Result<()> {
    let dir = backup_dir();
    let has_one = fs::read_dir(&dir)
        .map(|d| d.flatten().any(|e| e.path().extension().is_some_and(|x| x == "toml")))
        .unwrap_or(false);
    if !has_one {
        eprintln!("No backup yet: saving the controller's full config first (safety).");
        take_backup(ctx, &dir.join(format!("first-backup-{}.toml", chrono::Local::now().format("%Y%m%d-%H%M%S"))))?;
    }
    Ok(())
}

/// Show what would change, ask, write, then read back to check.
fn apply(ctx: &mut Ctx, rec: Record, old: &[u8], new_settings: &Value) -> Result<()> {
    let new = tuxsir_core::encode(rec, old, new_settings)?;
    let changes = settings::changes(&tuxsir_core::decode(rec, old)?, &tuxsir_core::decode(rec, &new)?);
    let writes = protocol::diff(rec, old, &new);
    if writes.is_empty() {
        eprintln!("Nothing to change: the controller already has these settings.");
        return Ok(());
    }

    let prefix = if rec == Record::Lights { "lights." } else { "" };
    eprintln!("Changes to {}:", rec.name());
    for c in &changes {
        let o = c.old.as_ref().map_or("(none)".into(), show_value);
        let n = c.new.as_ref().map_or("(none)".into(), show_value);
        let tag = if c.confirmed { "" } else { "   [guessed]" };
        eprintln!("  {prefix}{}: {o} -> {n}{tag}", c.path);
    }
    let guessed: Vec<_> = changes.iter().filter(|c| !c.confirmed).collect();
    if !guessed.is_empty() && !ctx.allow_guessed {
        bail!("{} of these settings aren't confirmed yet (marked [guessed]). Nothing was sent. Add --allow-guessed if you're sure.", guessed.len());
    }
    let packets: Vec<_> = writes.iter().flat_map(|w| w.packets()).collect();
    eprintln!("{} write packet(s):", packets.len());
    for p in &packets {
        eprintln!("  {}", protocol::show(p));
    }
    if ctx.dry_run {
        eprintln!("Dry run: nothing sent.");
        return Ok(());
    }
    let tested = ctx.pad.t.model.tested(&ctx.firmware);
    if !ctx.yes || !tested {
        let q = if tested { "Send these to the controller?".to_string() } else { format!("Firmware {} is untested. Send anyway?", ctx.firmware) };
        if !ask(&q)? {
            bail!("Cancelled. Nothing was sent.");
        }
    }
    ensure_first_backup(ctx)?;
    for w in &writes {
        ctx.pad.write(w)?;
    }
    let check = ctx.pad.read(rec)?;
    if check != new {
        bail!("The controller acknowledged the writes, but reading back shows something different. Consider `tuxsir restore` with your latest backup.");
    }
    eprintln!("Done, and checked: the controller now has these settings.");
    Ok(())
}

fn split_path(path: &str) -> (bool, &str) {
    match path.strip_prefix("lights") {
        Some("") => (true, ""),
        Some(rest) if rest.starts_with('.') => (true, &rest[1..]),
        _ => (false, path),
    }
}

// ------------------------------------------------------------------ main

fn main() {
    if let Err(e) = run(Cli::parse()) {
        eprintln!("tuxsir: {e:#}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    match &cli.command {
        Command::Man => {
            print!("{}", man::render()?);
            return Ok(());
        }
        Command::Keys => {
            for k in tuxsir_core::keys::all_names() {
                println!("{k}");
            }
            return Ok(());
        }
        _ => {}
    }

    let mut ctx = open(&cli)?;
    match &cli.command {
        Command::Info => {
            let active = ctx.pad.active_profile()?;
            println!("Controller:     GameSir {}", ctx.pad.t.model.name);
            println!("Connection:     {}", ctx.pad.t.connection);
            println!("Device:         {}", ctx.pad.t.path.display());
            let tested = if ctx.pad.t.model.tested(&ctx.firmware) { "tested" } else { "NOT tested" };
            println!("Firmware:       {} ({tested})", ctx.firmware);
            if let Some(d) = &ctx.dongle_firmware {
                println!("Dongle:         firmware {d}");
            }
            println!("Active profile: {active}");
        }
        Command::Backup { file } => {
            let f = file.clone().unwrap_or_else(|| backup_dir().join(format!("backup-{}.toml", chrono::Local::now().format("%Y%m%d-%H%M%S"))));
            take_backup(&mut ctx, &f)?;
        }
        Command::Restore { file } => {
            let b = Backup::from_toml(&fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?)?;
            if b.firmware != ctx.firmware {
                eprintln!("warning: this backup was made on firmware {}, the controller has {}.", b.firmware, ctx.firmware);
            }
            for (rec, want) in b.records()? {
                let have = ctx.pad.read(rec)?;
                if have == want {
                    eprintln!("{}: already identical.", rec.name());
                    continue;
                }
                // Restore is exact bytes, so guessed settings are fine here.
                let allow = ctx.allow_guessed;
                ctx.allow_guessed = true;
                let r = apply(&mut ctx, rec, &have, &tuxsir_core::decode(rec, &want)?);
                ctx.allow_guessed = allow;
                r?;
                // apply() only writes modelled settings; finish with the raw bytes.
                let now_bytes = if ctx.dry_run { have } else { ctx.pad.read(rec)? };
                let rest = protocol::diff(rec, &now_bytes, &want);
                if !rest.is_empty() {
                    eprintln!("{}: {} more raw byte range(s) to restore (settings not modelled by name).", rec.name(), rest.len());
                    for p in rest.iter().flat_map(|w| w.packets()) {
                        eprintln!("  {}", protocol::show(&p));
                    }
                    if !ctx.dry_run && (ctx.yes || ask("Send these too?")?) {
                        for w in &rest {
                            ctx.pad.write(w)?;
                        }
                        if ctx.pad.read(rec)? != want {
                            bail!("{}: read-back doesn't match the backup", rec.name());
                        }
                        eprintln!("{}: restored exactly.", rec.name());
                    }
                }
            }
        }
        Command::Export { target, file } => {
            let rec = record(target)?;
            let bytes = ctx.pad.read(rec)?;
            let f = SettingsFile {
                tuxsir: FileInfo { format: tuxsir_core::FILE_FORMAT, kind: SettingsFile::kind_of(rec).into(), firmware: ctx.firmware.clone() },
                settings: tuxsir_core::decode(rec, &bytes)?,
            };
            match file.as_deref() {
                None => print!("{}", f.to_toml()),
                Some(p) if p == Path::new("-") => print!("{}", f.to_toml()),
                Some(p) => {
                    if let Some(dir) = p.parent() {
                        fs::create_dir_all(dir).ok();
                    }
                    fs::write(p, f.to_toml())?;
                    eprintln!("Saved {} to {}", rec.name(), p.display());
                }
            }
        }
        Command::Import { file, target } => {
            let f = SettingsFile::from_toml(&fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?)?;
            let rec = match (target, f.tuxsir.kind.as_str()) {
                (Some(t), _) => record(t)?,
                (None, "lights") => Record::Lights,
                (None, _) => Record::Profile(ctx.pad.active_profile()?),
            };
            if SettingsFile::kind_of(rec) != f.tuxsir.kind {
                bail!("{} is a {} file; it can't go into {}", file.display(), f.tuxsir.kind, rec.name());
            }
            let old = ctx.pad.read(rec)?;
            apply(&mut ctx, rec, &old, &f.settings)?;
        }
        Command::Get { path, profile } => {
            let (lights, sub) = split_path(path.as_deref().unwrap_or(""));
            let rec = if lights { Record::Lights } else { profile_record(&mut ctx, profile)? };
            let v = tuxsir_core::decode(rec, &ctx.pad.read(rec)?)?;
            let v = if sub.is_empty() { v } else { settings::get(&v, sub)? };
            match v {
                Value::Table(t) => print!("{}", toml::to_string(&t)?),
                other => println!("{}", show_value(&other)),
            }
        }
        Command::Set { path, value, profile } => {
            let (lights, sub) = split_path(path);
            if sub.is_empty() {
                bail!("say which setting, e.g. left_stick.deadzone.initial");
            }
            let rec = if lights { Record::Lights } else { profile_record(&mut ctx, profile)? };
            let old = ctx.pad.read(rec)?;
            let mut v = tuxsir_core::decode(rec, &old)?;
            settings::set(&mut v, sub, settings::parse_value(value))?;
            apply(&mut ctx, rec, &old, &v)?;
        }
        Command::Profile { number } => match number {
            None => println!("{}", ctx.pad.active_profile()?),
            Some(n @ 1..=4) => {
                let p = protocol::set_active_packet(Record::Profile(*n));
                eprintln!("Switch to profile {n}: 1 packet: {}", protocol::show(&p));
                if ctx.dry_run {
                    eprintln!("Dry run: nothing sent.");
                } else if ctx.yes || ask("Send?")? {
                    ctx.pad.set_active(Record::Profile(*n))?;
                    eprintln!("Now on profile {}.", ctx.pad.active_profile()?);
                }
            }
            Some(_) => bail!("profiles are 1-4"),
        },
        Command::Keys | Command::Man => unreachable!(),
    }
    Ok(())
}
