//! Controller health check: how the sticks rest, how far they reach, how far
//! the triggers travel and how often reports come. Works only from the input
//! stream the pad sends anyway; nothing here sends anything to the pad.

use std::collections::BTreeSet;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::protocol::Input;

/// How long the sticks must be left alone.
const REST: Duration = Duration::from_secs(5);
/// Give up on getting an undisturbed rest and use what there is.
const REST_LIMIT: Duration = Duration::from_secs(20);
/// Moving more steps (of 128) than this at rest means the pad was touched. An
/// untouched stick moves 0-1; a nudge while putting the pad down moved it 9.
const TOUCHED: i16 = 4;
/// A "resting" stick this far out (steps) is being held.
const HELD: f32 = 32.0;
/// The edge is kept in this many directions, 5 degrees each.
pub const DIRECTIONS: usize = 72;
/// Two directions make one part of a lap.
const LAP_PARTS: usize = DIRECTIONS / 2;
const LAPS: u32 = 2;
/// Out this far counts as rolling round the edge.
const ROLLING: f32 = 0.6;
/// Trigger positions (0-255): fully squeezed, clearly squeezed, let go.
pub(crate) const FULL: u8 = 250;
const SQUEEZED: u8 = 128;
pub(crate) const RELEASED: u8 = 12;
/// Wait for the triggers to settle before reading where they stop.
const SETTLE: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    Rest,
    Roll,
    Squeeze,
    Done,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StickResult {
    /// Average resting place, % of travel from the centre (y down).
    pub x: f32,
    pub y: f32,
    /// Furthest from the centre it was seen at rest, % of travel.
    pub offset: f32,
    /// How much it moved by itself, in steps (one step is 0.8% of travel).
    pub jitter: u8,
    /// The rest was undisturbed.
    pub steady: bool,
    /// Every position seen at rest, in steps from the centre (y down).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spots: Vec<(i16, i16)>,
    /// Weakest reach over all directions, % (None = not rolled all the way).
    pub reach: Option<f32>,
    /// Direction of the weakest reach, degrees clockwise from right.
    pub weakest: Option<u16>,
    /// Reach in each direction, 1 = full travel.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub edge: Vec<Option<f32>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TriggerResult {
    /// Furthest squeezed, % (None = not squeezed).
    pub reach: Option<f32>,
    /// Where it stopped after letting go, %.
    pub released: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    pub left: StickResult,
    pub right: StickResult,
    pub lt: TriggerResult,
    pub rt: TriggerResult,
    /// Reports a second. Only on the cable: the dongle passes on fewer
    /// reports than the pad sends, so its count says nothing about the pad.
    pub rate: Option<f32>,
}

/// What the window shows while the check runs.
#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub step: Step,
    /// 0-1, for the whole step.
    pub done: f32,
    /// The pad was touched during the hands-off step, so it started over.
    pub touched: bool,
    pub left: Live,
    pub right: Live,
    /// Trigger now and furthest, 0-255, and whether it's finished.
    pub lt: (u8, u8, bool),
    pub rt: (u8, u8, bool),
}

#[derive(Debug, Clone, Serialize)]
pub struct Live {
    /// Now, 1 = full travel (y down).
    pub at: (f32, f32),
    /// 0-1 of the laps asked for.
    pub done: f32,
    pub edge: Vec<Option<f32>>,
}

#[derive(Default, Clone)]
pub(crate) struct Stick {
    now: (i16, i16),
    // At rest.
    n: u32,
    sum: (i64, i64),
    first: (i16, i16),
    lo: (i16, i16),
    hi: (i16, i16),
    furthest: f32,
    /// Never settled, so where it rests isn't known.
    restless: bool,
    spots: BTreeSet<(i16, i16)>,
    // Round the edge.
    edge: Vec<Option<f32>>,
    lap: u64,
    laps: u32,
    /// Laps asked for.
    goal: u32,
}

fn length(p: (i16, i16)) -> f32 {
    (p.0 as f32).hypot(p.1 as f32)
}
/// Steps from the centre to % of travel, to one decimal.
fn percent(steps: f32) -> f32 {
    (steps / 128.0 * 1000.0).round() / 10.0
}

impl Stick {
    pub(crate) fn new(goal: u32) -> Stick {
        Stick { edge: vec![None; DIRECTIONS], goal, ..Default::default() }
    }
    pub(crate) fn see(&mut self, raw: [u8; 2]) {
        self.now = (raw[0] as i16 - 128, raw[1] as i16 - 128);
    }
    /// Steps from the centre now.
    pub(crate) fn from_centre(&self) -> f32 {
        length(self.now)
    }
    fn restart_rest(&mut self) {
        *self = Stick { now: self.now, ..Stick::new(self.goal) };
    }
    /// Being touched: away from where this rest began, or held far out.
    fn touched(&self) -> bool {
        let p = self.now;
        length(p) > HELD || (self.n > 0 && ((p.0 - self.first.0).abs() > TOUCHED || (p.1 - self.first.1).abs() > TOUCHED))
    }
    fn rest(&mut self) {
        let p = self.now;
        if self.n == 0 {
            (self.first, self.lo, self.hi) = (p, p, p);
        }
        self.n += 1;
        self.sum = (self.sum.0 + p.0 as i64, self.sum.1 + p.1 as i64);
        self.lo = (self.lo.0.min(p.0), self.lo.1.min(p.1));
        self.hi = (self.hi.0.max(p.0), self.hi.1.max(p.1));
        self.furthest = self.furthest.max(length(p));
        if self.spots.len() < 200 {
            self.spots.insert(p);
        }
    }
    pub(crate) fn roll(&mut self) {
        // 127 is full travel right or down; 128 left or up.
        let (x, y) = (self.now.0 as f32 / 127.0, self.now.1 as f32 / 127.0);
        let r = x.hypot(y);
        if r < ROLLING {
            return;
        }
        let turn = y.atan2(x).to_degrees().rem_euclid(360.0);
        let d = (turn / 360.0 * DIRECTIONS as f32) as usize % DIRECTIONS;
        let r = (r * 1000.0).round() / 1000.0;
        self.edge[d] = Some(self.edge[d].map_or(r, |e| e.max(r)));
        if self.laps < self.goal {
            self.lap |= 1 << (d / 2);
            if self.lap.count_ones() as usize == LAP_PARTS {
                self.lap = 0;
                self.laps += 1;
            }
        }
    }
    pub(crate) fn rolled(&self) -> f32 {
        (self.laps as f32 + self.lap.count_ones() as f32 / LAP_PARTS as f32) / self.goal as f32
    }
    pub(crate) fn live(&self) -> Live {
        Live { at: (self.now.0 as f32 / 127.0, self.now.1 as f32 / 127.0), done: self.rolled().min(1.0), edge: self.edge.clone() }
    }
    fn result(&self) -> StickResult {
        let n = self.n.max(1) as f32;
        // Only a stick that went all the way round has a weakest direction.
        // Two neighbouring directions count together, as in a lap.
        let weakest = (self.laps > 0)
            .then(|| self.edge.chunks(2).map(|c| c.iter().flatten().fold(0f32, |a, b| a.max(*b))).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)))
            .flatten();
        StickResult {
            x: percent(self.sum.0 as f32 / n),
            y: percent(self.sum.1 as f32 / n),
            offset: percent(self.furthest),
            jitter: (self.hi.0 - self.lo.0).max(self.hi.1 - self.lo.1) as u8,
            steady: !self.restless && self.n > 0,
            spots: self.spots.iter().copied().collect(),
            reach: weakest.map(|(_, r)| (r.min(1.0) * 100.0).round()),
            weakest: weakest.map(|(i, _)| (i * 10 + 5) as u16),
            edge: if self.edge.iter().any(Option::is_some) { self.edge.clone() } else { Vec::new() },
        }
    }
}

#[derive(Default, Clone)]
pub(crate) struct Trigger {
    pub(crate) now: u8,
    pub(crate) peak: u8,
    /// Times squeezed clearly and let go again.
    pulls: u32,
    down: bool,
    let_go: Option<Duration>,
}

impl Trigger {
    pub(crate) fn squeeze(&mut self, t: Duration) {
        self.peak = self.peak.max(self.now);
        if self.now >= SQUEEZED {
            self.down = true;
            self.let_go = None;
        } else if self.now <= RELEASED && self.down {
            self.down = false;
            self.pulls += 1;
            self.let_go = Some(t);
        }
    }
    /// Reached the end and came back; or two tries that never got there.
    fn finished(&self, t: Duration) -> bool {
        (self.peak >= FULL || self.pulls >= 2) && self.let_go.is_some_and(|l| t >= l + SETTLE)
    }
    fn result(&self) -> TriggerResult {
        let pc = |v: u8| (v as f32 / 255.0 * 100.0).round();
        TriggerResult { reach: (self.peak >= SQUEEZED).then(|| pc(self.peak)), released: pc(self.now) }
    }
}

/// One run of the check. Feed it every report with the time since it began.
pub struct Check {
    wired: bool,
    step: Step,
    /// When this step began, and when the current undisturbed rest began.
    began: Option<Duration>,
    resting: Duration,
    touched: bool,
    left: Stick,
    right: Stick,
    lt: Trigger,
    rt: Trigger,
    now: Duration,
    /// Reports counted, and the times of the first and last of them.
    count: u32,
    counted: (Duration, Duration),
}

impl Check {
    pub fn new(wired: bool) -> Check {
        let z = Duration::ZERO;
        Check {
            wired, step: Step::Rest, began: None, resting: z, touched: false,
            left: Stick::new(LAPS), right: Stick::new(LAPS), lt: Trigger::default(), rt: Trigger::default(),
            now: z, count: 0, counted: (z, z),
        }
    }

    pub fn step(&self) -> Step {
        self.step
    }

    pub fn add(&mut self, i: &Input, t: Duration) {
        self.now = t;
        self.left.see(i.raw_left);
        self.right.see(i.raw_right);
        self.lt.now = i.raw_lt;
        self.rt.now = i.raw_rt;
        match self.step {
            Step::Rest => self.rest(t),
            Step::Roll => {
                self.left.roll();
                self.right.roll();
                if self.left.laps >= LAPS && self.right.laps >= LAPS {
                    self.go(Step::Squeeze);
                }
            }
            Step::Squeeze => {
                self.lt.squeeze(t);
                self.rt.squeeze(t);
                if self.lt.finished(t) && self.rt.finished(t) {
                    self.go(Step::Done);
                }
            }
            Step::Done => {}
        }
    }

    fn rest(&mut self, t: Duration) {
        let began = *self.began.get_or_insert_with(|| {
            self.resting = t;
            self.counted = (t, t);
            t
        });
        if self.count > 0 {
            self.counted.1 = t;
        }
        self.count += 1;
        if self.left.touched() || self.right.touched() {
            if t - began < REST_LIMIT {
                self.touched = true;
                self.resting = t;
                self.left.restart_rest();
                self.right.restart_rest();
                return;
            }
            self.left.restless |= self.left.touched();
            self.right.restless |= self.right.touched();
        }
        self.left.rest();
        self.right.rest();
        if t - self.resting >= REST {
            self.go(Step::Roll);
        }
    }

    fn go(&mut self, s: Step) {
        self.step = s;
        self.began = None;
    }

    /// Move on without finishing this step (what's missing isn't measured).
    pub fn skip(&mut self) {
        match self.step {
            Step::Rest => {
                self.left.restless = true;
                self.right.restless = true;
                self.go(Step::Roll);
            }
            Step::Roll => self.go(Step::Squeeze),
            Step::Squeeze => self.go(Step::Done),
            Step::Done => {}
        }
    }

    pub fn progress(&self) -> Progress {
        let trig = |x: &Trigger| (x.now, x.peak, x.finished(self.now));
        let done = match self.step {
            Step::Rest => (self.now.saturating_sub(self.resting).as_secs_f32() / REST.as_secs_f32()).min(1.0),
            Step::Roll => (self.left.rolled().min(1.0) + self.right.rolled().min(1.0)) / 2.0,
            Step::Squeeze => (trig(&self.lt).2 as u8 + trig(&self.rt).2 as u8) as f32 / 2.0,
            Step::Done => 1.0,
        };
        Progress { step: self.step, done, touched: self.touched, left: self.left.live(), right: self.right.live(), lt: trig(&self.lt), rt: trig(&self.rt) }
    }

    pub fn report(&self) -> Report {
        let span = (self.counted.1 - self.counted.0).as_secs_f32();
        Report {
            left: self.left.result(),
            right: self.right.result(),
            lt: self.lt.result(),
            rt: self.rt.result(),
            rate: (self.wired && span >= 2.0).then(|| ((self.count - 1) as f32 / span).round()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(l: (f32, f32), r: (f32, f32), lt: u8, rt: u8) -> Input {
        // Whole steps, as the pad sends them.
        let b = |v: f32| (128.0 + v).round().clamp(0.0, 255.0) as u8;
        let mut rep = vec![0u8; 64];
        rep[0] = 0x12;
        rep[54..58].copy_from_slice(&[b(l.0), b(l.1), b(r.0), b(r.1)]);
        rep[61] = lt;
        rep[62] = rt;
        Input::parse(&rep).unwrap()
    }
    struct Run {
        c: Check,
        ms: u64,
    }
    impl Run {
        fn new(wired: bool) -> Run {
            Run { c: Check::new(wired), ms: 0 }
        }
        /// Hold one position for some reports, one every millisecond.
        fn hold(&mut self, i: Input, n: u64) -> &mut Run {
            for _ in 0..n {
                self.c.add(&i, Duration::from_millis(self.ms));
                self.ms += 1;
            }
            self
        }
        fn lap(&mut self, reach: impl Fn(f32) -> f32) -> &mut Run {
            for d in 0..720 {
                let a = (d as f32 / 2.0).to_radians();
                let p = (a.cos() * 127.0 * reach(d as f32 / 2.0), a.sin() * 127.0 * reach(d as f32 / 2.0));
                self.hold(input(p, p, 0, 0), 1);
            }
            self
        }
    }
    /// The resting values in captures 001 and 126.
    fn owens_rest() -> Input {
        input((1.0, 0.0), (0.0, -8.0), 0, 0)
    }

    #[test]
    fn healthy_pad() {
        let mut r = Run::new(true);
        r.hold(owens_rest(), 5001);
        assert_eq!(r.c.step(), Step::Roll);
        r.lap(|_| 1.0);
        assert_eq!(r.c.step(), Step::Roll);
        assert!((r.c.progress().done - 0.5).abs() < 0.02);
        r.lap(|_| 1.0);
        assert_eq!(r.c.step(), Step::Squeeze);
        // One at a time is fine, and it waits until they're let go.
        r.hold(input((0.0, 0.0), (0.0, 0.0), 255, 0), 100).hold(owens_rest(), 500);
        assert_eq!((r.c.progress().lt.2, r.c.progress().rt.2), (true, false));
        r.hold(input((0.0, 0.0), (0.0, 0.0), 0, 255), 100);
        assert_eq!(r.c.step(), Step::Squeeze);
        r.hold(owens_rest(), 500);
        assert_eq!(r.c.step(), Step::Done);
        let p = r.c.report();
        assert_eq!((p.left.offset, p.left.jitter, p.left.steady), (0.8, 0, true));
        assert_eq!((p.right.x, p.right.y, p.right.offset), (0.0, -6.3, 6.3));
        assert!(p.left.reach.unwrap() >= 99.0);
        assert_eq!((p.lt.reach, p.lt.released, p.rt.reach), (Some(100.0), 0.0, Some(100.0)));
        assert_eq!(p.rate, Some(1000.0));
    }

    #[test]
    fn touching_a_stick_starts_the_rest_over() {
        let mut r = Run::new(false);
        r.hold(owens_rest(), 3000).hold(input((60.0, 0.0), (0.0, 0.0), 0, 0), 50).hold(owens_rest(), 4000);
        assert_eq!(r.c.step(), Step::Rest);
        assert!(r.c.progress().touched);
        r.hold(owens_rest(), 1500);
        assert_eq!(r.c.step(), Step::Roll);
        let p = r.c.report();
        // The touch isn't in the result, and there's no rate over the dongle.
        assert_eq!((p.left.offset, p.left.steady, p.rate), (0.8, true, None));
    }

    #[test]
    fn a_small_nudge_is_not_wobble() {
        let mut r = Run::new(true);
        r.hold(owens_rest(), 500).hold(input((1.0, 0.0), (0.0, 1.0), 0, 0), 80).hold(owens_rest(), 5100);
        let p = r.c.report();
        assert_eq!((r.c.step(), p.right.jitter, p.right.offset), (Step::Roll, 0, 6.3));
    }

    #[test]
    fn a_stick_that_never_settles_still_finishes() {
        let mut r = Run::new(true);
        for _ in 0..260 {
            r.hold(input((20.0, 0.0), (0.0, 0.0), 0, 0), 50).hold(input((0.0, 0.0), (0.0, 0.0), 0, 0), 50);
        }
        assert_eq!(r.c.step(), Step::Roll);
        let p = r.c.report();
        assert_eq!((p.left.steady, p.right.steady), (false, true));
        assert_eq!(p.left.jitter, 20);
    }

    #[test]
    fn finds_the_weak_direction() {
        let mut r = Run::new(true);
        r.hold(owens_rest(), 5001);
        // Only 80% towards the upper left (225 degrees clockwise from right).
        let worn = |d: f32| if (215.0..235.0).contains(&d) { 0.8 } else { 1.0 };
        r.lap(worn).lap(worn);
        let p = r.c.report();
        assert!((79.0..=81.0).contains(&p.left.reach.unwrap()), "{:?}", p.left.reach);
        assert!((215..235).contains(&p.left.weakest.unwrap()));
    }

    #[test]
    fn skipped_steps_are_not_measured() {
        let mut r = Run::new(true);
        r.hold(owens_rest(), 5001).hold(input((127.0, 0.0), (0.0, 0.0), 0, 0), 5);
        r.c.skip();
        r.c.skip();
        let p = r.c.report();
        assert_eq!(r.c.step(), Step::Done);
        assert_eq!((p.left.reach, p.lt.reach), (None, None));
    }

    #[test]
    fn a_worn_trigger_finishes_after_two_tries() {
        let mut r = Run::new(true);
        r.c.skip();
        r.c.skip();
        for _ in 0..2 {
            assert_eq!(r.c.step(), Step::Squeeze);
            r.hold(input((0.0, 0.0), (0.0, 0.0), 200, 255), 50).hold(input((0.0, 0.0), (0.0, 0.0), 8, 0), 500);
        }
        assert_eq!(r.c.step(), Step::Done);
        let p = r.c.report();
        assert_eq!((p.lt.reach, p.lt.released), (Some(78.0), 3.0));
    }
}
