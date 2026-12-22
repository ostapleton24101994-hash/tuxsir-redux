//! Following the pad's own calibration (started with its buttons) from the
//! input stream, so the app can guide someone through it. Nothing here sends
//! anything: the pad does it all itself. Worked out from capture 141:
//! the pad keeps streaming while it calibrates, starts once View + Menu +
//! Home have been held for 2 seconds, and takes each press of A as "next".

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::health::{Live, Stick, Trigger, FULL, RELEASED};
use crate::protocol::Input;

/// How long the buttons must be held (sticks: capture 141; gyro: the manual).
const HOLD_STICKS: Duration = Duration::from_millis(2100);
const HOLD_GYRO: Duration = Duration::from_secs(3);
/// Times round the edge, as the manual asks.
pub const LAPS: u32 = 3;
/// Pressing A shakes the sticks by about 6 steps; further out is a thumb.
const TOUCHED: f32 = 12.0;
/// How long the pad must lie still to read its motion sensors, how much they
/// may jump about meanwhile, and how long to leave it after the buttons.
const STILL: Duration = Duration::from_secs(1);
const STILL_JITTER: i16 = 60;
const SETTLE: Duration = Duration::from_millis(800);
/// A good result: Owen's pad went from 23 to 0.4, and from 34 to 1 degrees.
const GOOD_DRIFT: f32 = 6.0;
const GOOD_TILT: f32 = 4.0;
/// Two presses of A closer together than this are one.
const BOUNCE: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Sticks,
    Gyro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    /// Holding the buttons that start it.
    Hold,
    /// Held long enough: let go.
    Release,
    /// Hands off, then A.
    Centre,
    /// Triggers and sticks through their whole range, then A.
    Range,
    /// Gyro: leave it lying still while the result is read.
    Settle,
    Done,
}

/// What the motion sensors say while the pad lies flat and still.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Motion {
    /// Turning it reports while still, raw (0 is perfect).
    pub drift: f32,
    /// How far from flat it thinks it is, degrees.
    pub tilt: f32,
}

/// Averages the motion sensors over a second without movement.
#[derive(Default)]
struct Still {
    since: Option<Duration>,
    n: f32,
    sum: [f32; 6],
    lo: [i16; 3],
    hi: [i16; 3],
}

impl Still {
    fn add(&mut self, i: &Input, t: Duration) -> Option<Motion> {
        let since = *self.since.get_or_insert_with(|| {
            (self.lo, self.hi) = (i.gyro, i.gyro);
            t
        });
        for a in 0..3 {
            self.lo[a] = self.lo[a].min(i.gyro[a]);
            self.hi[a] = self.hi[a].max(i.gyro[a]);
            if self.hi[a].saturating_sub(self.lo[a]) > STILL_JITTER {
                *self = Still::default();
                return None;
            }
            self.sum[a] += i.gyro[a] as f32;
            self.sum[a + 3] += i.accel[a] as f32;
        }
        self.n += 1.0;
        if t < since + STILL {
            return None;
        }
        let m = self.sum.map(|s| s / self.n);
        *self = Still::default();
        let round = |v: f32| (v * 10.0).round() / 10.0;
        let pull = (m[3] * m[3] + m[4] * m[4] + m[5] * m[5]).sqrt().max(1.0);
        Some(Motion { drift: round(m[0].abs().max(m[1].abs()).max(m[2].abs())), tilt: round((m[4] / pull).clamp(-1.0, 1.0).acos().to_degrees()) })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub stage: Stage,
    /// 0-1 of the hold.
    pub held: f32,
    /// Buttons down right now.
    pub pressed: Vec<&'static str>,
    /// A stick or trigger was being touched when the centre was set.
    pub centre_touched: bool,
    /// Everything went through its whole range before the last A.
    pub complete: bool,
    pub left: Live,
    pub right: Live,
    /// Trigger now and furthest, 0-255.
    pub lt: (u8, u8),
    pub rt: (u8, u8),
    /// Gyro only: lying still before and after.
    pub before: Option<Motion>,
    pub after: Option<Motion>,
}

pub struct Calibration {
    kind: Kind,
    stage: Stage,
    held_since: Option<Duration>,
    /// Ignore A until it's been let go once, and for a moment after a press.
    a_down: bool,
    a_at: Duration,
    now: Duration,
    pressed: Vec<&'static str>,
    centre_touched: bool,
    complete: bool,
    left: Stick,
    right: Stick,
    lt: Trigger,
    rt: Trigger,
    still: Still,
    let_go: Duration,
    before: Option<Motion>,
    after: Option<Motion>,
}

impl Calibration {
    pub fn new(kind: Kind) -> Calibration {
        let z = Duration::ZERO;
        Calibration {
            kind, stage: Stage::Hold, held_since: None, a_down: true, a_at: z, now: z, pressed: Vec::new(),
            centre_touched: false, complete: false, left: Stick::new(LAPS), right: Stick::new(LAPS),
            lt: Trigger::default(), rt: Trigger::default(), still: Still::default(), let_go: z, before: None, after: None,
        }
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    fn combo(&self) -> (&'static [&'static str], Duration) {
        match self.kind {
            Kind::Sticks => (&["view", "menu", "home"], HOLD_STICKS),
            Kind::Gyro => (&["m", "share"], HOLD_GYRO),
        }
    }

    pub fn add(&mut self, i: &Input, t: Duration) {
        self.now = t;
        self.pressed.clone_from(&i.pressed);
        self.left.see(i.raw_left);
        self.right.see(i.raw_right);
        self.lt.now = i.raw_lt;
        self.rt.now = i.raw_rt;
        let a = i.pressed.contains(&"a");
        let next = a && !self.a_down && t >= self.a_at + BOUNCE;
        self.a_down = a;
        if next {
            self.a_at = t;
        }
        let (keys, hold) = self.combo();
        let down = keys.iter().filter(|k| i.pressed.contains(k)).count();
        match self.stage {
            Stage::Hold if down == keys.len() => {
                if t >= *self.held_since.get_or_insert(t) + hold {
                    self.stage = Stage::Release;
                }
            }
            Stage::Hold => {
                self.held_since = None;
                if self.kind == Kind::Gyro && i.pressed.is_empty() {
                    self.before = self.still.add(i, t).or(self.before);
                }
            }
            Stage::Release if down == 0 => {
                self.stage = if self.kind == Kind::Sticks { Stage::Centre } else { Stage::Settle };
                self.still = Still::default();
                self.let_go = t;
            }
            Stage::Settle if t >= self.let_go + SETTLE => {
                if let Some(m) = self.still.add(i, t) {
                    self.after = Some(m);
                    self.complete = m.drift <= GOOD_DRIFT && m.tilt <= GOOD_TILT;
                    self.stage = Stage::Done;
                }
            }
            Stage::Centre if next => {
                self.centre_touched = self.left.from_centre() > TOUCHED || self.right.from_centre() > TOUCHED || self.lt.now > RELEASED || self.rt.now > RELEASED;
                self.stage = Stage::Range;
            }
            Stage::Range => {
                self.left.roll();
                self.right.roll();
                self.lt.squeeze(t);
                self.rt.squeeze(t);
                if next {
                    self.complete = self.left.rolled() >= 1.0 && self.right.rolled() >= 1.0 && self.lt.peak >= FULL && self.rt.peak >= FULL;
                    self.stage = Stage::Done;
                }
            }
            _ => {}
        }
    }

    pub fn progress(&self) -> Progress {
        let (_, hold) = self.combo();
        let held = match (self.stage, self.held_since) {
            (Stage::Hold, Some(s)) => ((self.now - s).as_secs_f32() / hold.as_secs_f32()).min(1.0),
            (Stage::Hold, None) => 0.0,
            _ => 1.0,
        };
        Progress {
            stage: self.stage,
            held,
            pressed: self.pressed.clone(),
            centre_touched: self.centre_touched,
            complete: self.complete,
            left: self.left.live(),
            right: self.right.live(),
            lt: (self.lt.now, self.lt.peak),
            rt: (self.rt.now, self.rt.peak),
            before: self.before,
            after: self.after,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Run {
        c: Calibration,
        ms: u64,
    }
    impl Run {
        fn new(kind: Kind) -> Run {
            Run { c: Calibration::new(kind), ms: 0 }
        }
        /// Bytes as in capture 141: raw sticks (steps from centre), triggers, buttons.
        fn hold(&mut self, l: (i32, i32), r: (i32, i32), t: (u8, u8), buttons: [u8; 3], ms: u64) -> &mut Run {
            let mut rep = vec![0u8; 64];
            rep[0] = 0x12;
            for (at, v) in [(54, l.0), (55, l.1), (56, r.0), (57, r.1)] {
                rep[at] = (128 + v).clamp(0, 255) as u8;
            }
            rep[58..61].copy_from_slice(&buttons);
            (rep[61], rep[62]) = t;
            let i = Input::parse(&rep).unwrap();
            for _ in 0..ms {
                self.c.add(&i, Duration::from_millis(self.ms));
                self.ms += 1;
            }
            self
        }
        fn motion(&mut self, m: ([i16; 3], [i16; 3]), b: [u8; 3], ms: u64) -> &mut Run {
            let mut rep = vec![0u8; 64];
            rep[0] = 0x12;
            rep[54..58].copy_from_slice(&[128; 4]);
            rep[58..61].copy_from_slice(&b);
            for (n, v) in m.0.iter().chain(&m.1).enumerate() {
                rep[13 + n * 2..15 + n * 2].copy_from_slice(&v.to_le_bytes());
            }
            let i = Input::parse(&rep).unwrap();
            for _ in 0..ms {
                self.c.add(&i, Duration::from_millis(self.ms));
                self.ms += 1;
            }
            self
        }
        fn buttons(&mut self, b: [u8; 3], ms: u64) -> &mut Run {
            self.hold((0, 0), (0, 0), (0, 0), b, ms)
        }
        fn started() -> Run {
            let mut r = Run::new(Kind::Sticks);
            r.buttons(NONE, 500).buttons(COMBO, 4700).buttons([0x0f, 0x10, 0x01], 20).buttons(NONE, 1000);
            assert_eq!(r.c.stage(), Stage::Centre);
            r
        }
        fn laps(&mut self, n: i32) -> &mut Run {
            for d in 0..360 * n {
                let a = (d as f32).to_radians();
                let p = ((a.cos() * 127.0).round() as i32, (a.sin() * 127.0).round() as i32);
                self.hold(p, p, (0, 0), NONE, 1);
            }
            self
        }
    }
    const NONE: [u8; 3] = [0x0f, 0, 0];
    const COMBO: [u8; 3] = [0x0f, 0x30, 0x01];
    const A: [u8; 3] = [0x2f, 0, 0];

    #[test]
    fn like_capture_141() {
        let mut r = Run::started();
        // Pressing A shakes the sticks a little (61.92 s in the capture).
        r.hold((5, 2), (-5, 2), (0, 0), A, 130).buttons(NONE, 500);
        assert_eq!((r.c.stage(), r.c.progress().centre_touched), (Stage::Range, false));
        r.hold((0, 0), (0, 0), (255, 0), NONE, 50).hold((0, 0), (0, 0), (0, 255), NONE, 50).laps(3);
        let p = r.c.progress();
        assert_eq!((p.stage, p.left.done, p.lt.1, p.rt.1), (Stage::Range, 1.0, 255, 255));
        r.buttons(A, 130);
        assert_eq!((r.c.stage(), r.c.progress().complete), (Stage::Done, true));
    }

    #[test]
    fn needs_all_three_buttons_for_two_seconds() {
        let mut r = Run::new(Kind::Sticks);
        // View + Menu alone, then all three too briefly.
        r.buttons([0x0f, 0x30, 0], 3000).buttons(COMBO, 1500).buttons(NONE, 100);
        assert_eq!((r.c.stage(), r.c.progress().held), (Stage::Hold, 0.0));
        r.buttons(COMBO, 2200);
        assert_eq!(r.c.stage(), Stage::Release);
    }

    #[test]
    fn notices_a_held_stick_and_an_early_a() {
        let mut r = Run::started();
        r.hold((0, 60), (0, 0), (0, 0), A, 100).buttons(NONE, 500);
        assert!(r.c.progress().centre_touched);
        r.laps(1).buttons(NONE, 50).buttons(A, 100);
        assert_eq!((r.c.stage(), r.c.progress().complete), (Stage::Done, false));
    }

    #[test]
    fn one_press_of_a_is_one_step() {
        let mut r = Run::started();
        r.buttons(A, 50).buttons(NONE, 10).buttons(A, 50).buttons(NONE, 400);
        assert_eq!(r.c.stage(), Stage::Range);
    }

    #[test]
    fn gyro() {
        let mut r = Run::new(Kind::Gyro);
        // Averages from Owen's pad, before (capture 001) and after (2026-12-22).
        let old = ([-30, 2, 0], [-1284, 12230, 8225]);
        let new = ([0, 0, 0], [18, 8213, -123]);
        r.motion(old, NONE, 1500);
        // M is 0x20 and Share 0x02 in the last byte.
        r.motion(old, [0x0f, 0, 0x22], 3100);
        assert_eq!(r.c.stage(), Stage::Release);
        r.motion(new, NONE, 900);
        // Being picked up starts the reading over.
        r.motion(([900, 0, 0], new.1), NONE, 100).motion(new, NONE, 900);
        assert_eq!(r.c.stage(), Stage::Settle);
        r.motion(new, NONE, 200);
        let p = r.c.progress();
        assert_eq!((p.stage, p.complete), (Stage::Done, true));
        assert_eq!(p.before, Some(Motion { drift: 30.0, tilt: 34.2 }));
        assert_eq!(p.after, Some(Motion { drift: 0.0, tilt: 0.9 }));
    }

    #[test]
    fn gyro_that_did_not_take() {
        let old = ([-30, 2, 0], [-1284, 12230, 8225]);
        let mut r = Run::new(Kind::Gyro);
        r.motion(old, [0x0f, 0, 0x22], 3100).motion(old, NONE, 2000);
        let p = r.c.progress();
        assert_eq!((p.stage, p.complete, p.before), (Stage::Done, false, None));
    }
}
