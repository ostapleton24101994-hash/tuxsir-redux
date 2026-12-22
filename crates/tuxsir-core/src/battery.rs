//! How long the battery will last, from how fast its level has been falling.
//! The level seems to follow the battery's voltage, so this is a rough guess
//! and says nothing until it has seen enough.

use serde::{Deserialize, Serialize};

/// Not counted after switching on or unplugging: the level is still settling.
const SETTLE: f64 = 120.0;
/// Longer than this without news: it was off or asleep, so start again.
const GAP: f64 = 60.0;
/// A bigger jump than this at once isn't normal use.
const JUMP: u8 = 3;
/// Seen this much drop (%) before saying anything.
const ENOUGH: f64 = 5.0;
/// Go by mostly the last 15% used, so changed settings show up in the estimate.
const REMEMBER: f64 = 15.0;

/// What's been learned about one controller. Kept between sessions.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Drain {
    /// How far the level fell (%), and how long that took (seconds of use).
    pub drop: f64,
    pub secs: f64,
}

#[derive(Clone, Copy, Debug)]
struct Run {
    began: f64,
    last: f64,
    /// Lowest level so far. Small rises are noise.
    low: u8,
    /// When it reached `low`, once it has fallen at least once.
    step: Option<f64>,
}

#[derive(Default, Debug)]
pub struct Meter {
    pub drain: Drain,
    run: Option<Run>,
}

impl Meter {
    pub fn new(drain: Drain) -> Meter {
        Meter { drain, run: None }
    }

    /// The level now (`at` in seconds). `on_battery`: no cable or charger.
    /// True when something was learned, so it's worth saving.
    pub fn note(&mut self, level: u8, on_battery: bool, at: f64) -> bool {
        // 0 shows up for a moment when the controller drops off the dongle.
        if level == 0 {
            return false;
        }
        if !on_battery {
            self.run = None;
            return false;
        }
        let fresh = Run { began: at, last: at, low: level, step: None };
        let run = self.run.get_or_insert(fresh);
        if !(0.0..=GAP).contains(&(at - run.last)) || level.abs_diff(run.low) > JUMP {
            *run = fresh;
        }
        run.last = at;
        if at - run.began < SETTLE {
            run.low = level;
            return false;
        }
        if level >= run.low {
            return false;
        }
        let fell = (run.low - level) as f64;
        run.low = level;
        // The first fall only starts the clock: that percent was partly used already.
        let Some(since) = run.step.replace(at) else { return false };
        self.drain.drop += fell;
        self.drain.secs += at - since;
        if self.drain.drop > REMEMBER {
            let keep = REMEMBER / self.drain.drop;
            self.drain.drop *= keep;
            self.drain.secs *= keep;
        }
        true
    }

    /// Hours left at this level, once enough has been seen.
    pub fn hours(&self, level: u8) -> Option<f64> {
        let d = self.drain;
        if d.drop < ENOUGH || d.secs <= 0.0 || level == 0 {
            return None;
        }
        let an_hour = d.drop / d.secs * 3600.0;
        // Outside this it isn't a believable reading.
        (1.0..=60.0).contains(&an_hour).then(|| level as f64 / an_hour)
    }
}

/// "about 8 hours", "about 2½ hours", "about half an hour".
pub fn words(hours: f64) -> String {
    if hours >= 3.0 {
        return format!("about {} hours", hours.round());
    }
    match (hours * 2.0).round() as u32 {
        0 => "less than half an hour".into(),
        1 => "about half an hour".into(),
        2 => "about 1 hour".into(),
        h => format!("about {}{} hours", h / 2, if h % 2 == 1 { "½" } else { "" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Use it for `mins`, a reading every 5 s, losing `rate` % an hour.
    fn play(m: &mut Meter, from: f64, rate: f64, start: f64, mins: f64) -> (f64, f64) {
        let mut t = 0.0;
        while t <= mins * 60.0 {
            m.note((from - rate * t / 3600.0).round() as u8, true, start + t);
            t += 5.0;
        }
        (from - rate * mins / 60.0, start + mins * 60.0)
    }

    #[test]
    fn quiet_until_it_has_seen_enough_then_about_right() {
        let mut m = Meter::default();
        play(&mut m, 90.0, 8.0, 0.0, 30.0);
        assert_eq!(m.hours(86), None);
        let mut m = Meter::default();
        play(&mut m, 90.0, 8.0, 0.0, 60.0);
        let h = m.hours(82).unwrap();
        assert!((h - 82.0 / 8.0).abs() < 1.0, "{h}");
    }

    /// Levels from captures 112-123 (dongle), as they came in.
    #[test]
    fn real_recordings_make_sense() {
        let mut m = Meter::default();
        let clock = |h: u32, mi: u32, s: u32| (h * 3600 + mi * 60 + s) as f64;
        let steps = [(clock(1, 16, 3), 90), (clock(1, 18, 43), 89), (clock(1, 27, 5), 0), (clock(1, 28, 9), 88), (clock(1, 31, 50), 0), (clock(1, 31, 51), 88), (clock(1, 34, 23), 87), (clock(1, 35, 6), 87)];
        for w in steps.windows(2) {
            let mut t = w[0].0;
            while t < w[1].0 {
                m.note(w[0].1, true, t);
                t += 5.0;
            }
        }
        // Too little for an estimate, and the zeros did no harm.
        assert!(m.drain.drop <= 2.0 && m.hours(87).is_none(), "{:?}", m.drain);
    }

    #[test]
    fn time_off_and_on_the_cable_doesnt_count() {
        let mut m = Meter::default();
        let (l, t) = play(&mut m, 90.0, 8.0, 0.0, 60.0);
        let before = m.drain;
        // Off overnight, then a wired hour at 100% that doesn't count.
        m.note(l as u8 - 1, true, t + 30000.0);
        for i in 0..720 {
            m.note(100, false, t + 30000.0 + i as f64 * 5.0);
        }
        // Unplugged: the level sinks back quickly at first.
        m.note(99, true, t + 40000.0);
        for (i, l) in [97, 95, 93, 92].into_iter().enumerate() {
            m.note(l, true, t + 40010.0 + i as f64 * 20.0);
        }
        assert_eq!(m.drain, before);
    }

    #[test]
    fn follows_a_change_in_use() {
        let mut m = Meter::default();
        let (l, t) = play(&mut m, 100.0, 8.0, 0.0, 240.0);
        play(&mut m, l, 16.0, t, 180.0);
        let h = m.hours(20).unwrap();
        assert!((h - 20.0 / 16.0).abs() < 0.25, "{h}");
    }

    #[test]
    fn noise_doesnt_count_as_use() {
        let mut m = Meter::default();
        for i in 0..2000 {
            m.note(if i % 2 == 0 { 80 } else { 81 }, true, i as f64 * 5.0);
        }
        assert_eq!(m.drain, Drain::default());
        // The clock going backwards or a wild rate gives nothing silly.
        m.note(79, true, 5.0);
        assert_eq!(Meter::new(Drain { drop: 10.0, secs: 60.0 }).hours(50), None);
    }

    #[test]
    fn in_words() {
        let w: Vec<String> = [8.4, 3.0, 2.6, 1.9, 1.1, 0.5, 0.1].into_iter().map(words).collect();
        assert_eq!(w, ["about 8 hours", "about 3 hours", "about 2½ hours", "about 2 hours", "about 1 hour", "about half an hour", "less than half an hour"]);
    }
}
