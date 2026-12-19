//! The man page: generated from the same definitions as --help, plus the
//! sections clap doesn't know about.

use clap::CommandFactory;

use crate::Cli;

const EXTRA: &str = r#".SH SETTINGS
Settings are named with dotted paths. Run
.B tuxsir get
to see every setting in a profile, or
.B tuxsir get lights
for the lights. Common ones:
.TP
.B report_rate
250, 500 or 1000 (Hz).
.TP
.B vibration.left
Grip vibration, % (the official app offers 0, 25, 50, 75, 100).
.TP
.BR left_stick.deadzone.initial ", " left_stick.deadzone.max
Deadzone, % (0\-100). Same for
.BR anti_deadzone ,
and for
.BR right_stick .
.TP
.B left_stick.curve.points
Five [x, y] points on 0\-255 that the controller joins up into the response curve.
.TP
.B left_stick.output
left_stick, right_stick, direction_keys or mouse.
.TP
.B lt.hair_trigger.mode
off, adaptive or fixed. Same for
.BR rt .
.TP
.B buttons.a.map
Up to three targets for a button, e.g. ["lb"]. Empty means the button does its normal job. Buttons: up down left right lb rb l3 r3 a b x y home view menu share l4 r4.
.TP
.B macros.l4
Macro on the L4 back button: enabled, long_press, repeat, and a list of actions (key, hold_ms, gap_ms).
.TP
.B motion.aim.activate
Gyro: off, hold, toggle or always. Also
.BR activate_button ,
.B x_axis
(roll, yaw, yaw_roll) and
.BR output .
.TP
.B lights.active_slot
Animation slot playing now, 1\-4.
.TP
.B lights.slots.1.brightness
0\-100. Also
.B speed
(1\-20) and
.B keyframes
(1\-5, each with colours led1 (left), led2 (top), led3 (right), led4 (bottom), as #rrggbb).
.PP
Settings whose meaning is only guessed so far are marked
.B [guessed]
when you change them, and need
.BR \-\-allow\-guessed .
.SH SAFETY
Before anything is written, tuxsir shows each setting that will change and the exact packets, and asks for confirmation (unless
.BR \-\-yes ).
Before the very first write it saves a full backup automatically. After writing it reads the settings back to check them.
.PP
tuxsir never sends firmware, bootloader or update commands.
.SH FILES
.TP
.I ~/Documents/TuxSir/backups/
Full backups (made by
.B tuxsir backup
and automatically before the first write).
.TP
.I ~/Documents/TuxSir/
A good place for exported profiles: your config library.
.SH EXAMPLES
.TP
.B tuxsir info
Check the controller is found.
.TP
.B tuxsir backup
Save everything.
.TP
.B tuxsir set left_stick.deadzone.initial 5
Smaller left-stick deadzone on the active profile.
.TP
.B tuxsir set \-p 3 buttons.l4.map lb
Make the L4 back button press LB in profile 3.
.TP
.B tuxsir set lights.slots.1.keyframes.1.led2 '#00aaff'
Colour the top LED.
.TP
.B tuxsir export 2 ~/Documents/TuxSir/fps.toml
Save profile 2 to a file;
.B tuxsir import ~/Documents/TuxSir/fps.toml 4
loads it into profile 4.
.SH REQUIREMENTS
The controller must be connected by cable or the 2.4 GHz dongle, in XInput mode (green light; Menu + Share cycles the modes). Access to its /dev/hidraw node needs a udev rule (padctl installs one), or root.
.SH NOTES
Unofficial: not affiliated with or endorsed by GameSir. The protocol was worked out by observing USB traffic only. Use at your own risk.
.SH SEE ALSO
Project page and protocol notes: https://github.com/ostapleton24101994-hash/tuxsir-redux
"#;

pub fn render() -> std::io::Result<String> {
    let cmd = Cli::command();
    let man = clap_mangen::Man::new(cmd.clone());
    let mut out = Vec::new();
    man.render_title(&mut out)?;
    man.render_name_section(&mut out)?;
    man.render_synopsis_section(&mut out)?;
    man.render_description_section(&mut out)?;
    man.render_options_section(&mut out)?;
    // One section listing every command with its long help.
    out.extend_from_slice(b".SH COMMANDS\n");
    for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set()) {
        let args: Vec<String> = sub
            .get_positionals()
            .map(|a| {
                let n = a.get_id().as_str().to_uppercase();
                if a.is_required_set() { n } else { format!("[{n}]") }
            })
            .collect();
        out.extend_from_slice(format!(".TP\n.B tuxsir {} {}\n", sub.get_name(), args.join(" ")).as_bytes());
        let about = sub.get_long_about().or(sub.get_about()).map(|s| s.to_string()).unwrap_or_default();
        let opts: Vec<String> = sub
            .get_arguments()
            .filter(|a| !a.is_global_set() && a.get_short().is_some())
            .map(|a| format!("\\-{} {}", a.get_short().unwrap(), a.get_id().as_str().to_uppercase()))
            .collect();
        let about = about.replace('\n', "\n.br\n").replace('-', "\\-");
        out.extend_from_slice(about.as_bytes());
        if !opts.is_empty() {
            out.extend_from_slice(format!("\n.br\nOptions: {}", opts.join(", ")).as_bytes());
        }
        out.push(b'\n');
    }
    out.extend_from_slice(EXTRA.as_bytes());
    man.render_version_section(&mut out)?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}
