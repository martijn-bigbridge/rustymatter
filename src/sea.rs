//! The Sea theme's scene (DESIGN.md §4): a calm sea with a horizon behind the whole window, and now
//! and then dolphins, orcas, whales, boats or gulls passing by. Around the composer lies a beach with
//! crabs, turtles and bottles with a message, and a click on the water makes a flying fish jump.
//!
//! This is the one animation loop in the app, so it is kept small: it runs at [`CALM_FPS`]
//! ([`LIVELY_FPS`] while an animal passes) and only while the window is active, nothing covers the
//! scene, the setting is on and the system does not ask for reduced motion. Frames that only move the sea reuse the cached views (see `Shell::render`).
use gpui::*;
use std::f32::consts::TAU;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Frames per second for the slow waves, and while something quick passes by.
const CALM_FPS: u64 = 12;
const LIVELY_FPS: u64 = 30;
/// Rows of waves between the horizon and the bottom of the window.
const ROWS: usize = 22;
/// Seconds of moving sea before the first visitor, and the range between the next ones.
const FIRST_VISIT: f32 = 12.;
const VISIT_EVERY: std::ops::Range<f32> = 25. ..70.;
const FIRST_BOTTLE: f32 = 35.;
const BOTTLE_EVERY: std::ops::Range<f32> = 180. ..420.;
const FIRST_TURTLE: f32 = 60.;
const TURTLE_EVERY: std::ops::Range<f32> = 90. ..240.;

const SKY: [u32; 2] = [0x5fb0d3, 0xe6f3ec];
const WATER: [u32; 2] = [0x69b3bf, 0x0e566b];
const SUN: u32 = 0xfffbe6;
const GLOW: u32 = 0xfffadc;
const BEAST: u32 = 0x2f6278;
const BELLY: u32 = 0xe4f1f2;
const GULL: u32 = 0x38596a;
const FISH: u32 = 0x2b6f9c;
const WING: u32 = 0xcfeaf5;
const SHALLOW: u32 = 0x86cbc8;
/// The beach from its upper edge to the bottom of the window.
pub const SAND: [u32; 2] = [0xf3e6c8, 0xeddcb4];
const WET: u32 = 0xcbb68b;
const CRAB: u32 = 0xd9583f;
const HEAP: u32 = 0xc9ab74;
/// Room between the beach's lower block (composer, typing line) and the bottom of the window.
pub const MARGIN: f32 = 14.;
/// The working day of the sun: it rises at the first hour and has reached its evening place at the second.
const SUNRISE: f32 = 8.;
const EVENING: f32 = 17.5;
/// Seconds between two waves on the beach.
const SWASH: f32 = 9.;
/// Flying fish in the air at once.
const MAX_FISH: usize = 8;

// Drawn facing right around (0, 0), y down. Absolute M L Q C Z only (see `trace`).
const DOLPHIN: &str = "M50 4Q44 0 38-2C34-10 24-14 12-15L4-16C0-24-6-29-13-30C-10-24-10-18-11-13C-26-9-38-1-46 8C-54 6-60 8-65 13C-58 13-52 14-48 15C-50 20-50 25-47 30C-42 24-40 17-40 12C-28 12-8 14 8 12C22 11 34 9 40 7Q46 7 50 4Z";
const DOLPHIN_BELLY: &str = "M46 5C30 6 6 5-24 10C-8 14 4 13 8 12C22 11 34 9 40 7Z";
const DOLPHIN_FIN: &str = "M18 8C14 18 8 24-1 27C1 20 3 14 7 9Z";
const WHALE_BACK: &str = "M-62 8C-40-12-22-14-20-15L-27-21Q-16-20-10-16C14-22 44-18 60 8Z";
const WHALE_TAIL: &str = "M-7 10Q-3-12-4-26C-14-24-26-30-32-42C-18-43-6-40 0-32C6-40 18-43 32-42C26-30 14-24 4-26Q3-12 7 10Z";
const SAILS: &str = "M1-36Q17-18 18-7L1-7ZM-2-31L-2-7L-14-7Z";
const FLYING_FISH: &str = "M34 0C26-6 10-8-8-5L-24-2L-38-11L-32 0L-40 13L-23 3C-6 7 20 7 34 0Z";
const FISH_BELLY: &str = "M32 1C20 6-4 6-22 2C-4 3 18 3 32 1Z";
const FISH_WING: &str = "M12-3C4-20-14-31-32-33C-28-20-14-6 4-1Z";
const SHELL: &str = "M-2 6C-9 3-10-3-7-6Q-4-9 0-9Q4-9 7-6C10-3 9 3 2 6Z";
const ORCA: &str = "M52 4C48-6 36-13 18-15L10-16C8-30 4-40-2-46C-5-34-6-24-8-16C-26-13-42-4-52 6C-60 4-66 6-72 12C-64 12-58 14-54 14C-56 20-56 25-52 31C-47 24-44 18-43 13C-28 16-8 18 12 16C30 15 46 12 52 4Z";
const ORCA_BELLY: &str = "M50 7C34 8 14 8-2 11C-12 12-22 12-34 14C-20 16-6 17 12 16C30 15 43 12 50 7Z";
const ORCA_PATCH: &str = "M25-5C28-10 36-9 40-4C36-2 29-2 25-5Z";
const ORCA_SADDLE: &str = "M-9-14C-15-12-22-9-29-5C-20-5-13-7-8-10Z";
const ORCA_FIN: &str = "M20 11C19 21 11 29 0 31C0 24 4 16 10 11Z";
const HUMPBACK: &str = "M70 2C66-10 44-18 18-18C4-18-6-20-12-23C-16-20-20-16-24-13C-44-8-62 0-76 8C-84 4-94 4-102 10C-94 12-86 15-82 17C-86 24-86 30-82 37C-76 29-70 22-66 16C-44 20-14 24 14 22C42 20 66 14 70 2Z";
const HUMPBACK_BELLY: &str = "M69 6C48 6 24 6-4 13C-14 16-24 18-36 19C-18 22 0 23 14 22C40 20 62 15 69 6Z";
const HUMPBACK_GROOVES: &str = "M64 9C44 10 22 11-2 16L-2 16.8C22 12 44 11 64 9.8ZM58 13C40 14 20 16-6 19.4L-6 20.2C20 17 40 15 58 13.8Z";
const HUMPBACK_FLIPPER: &str = "M27 12C24 32 9 48-10 55C-9 41 1 23 13 12Z";
const HULL: &str = "M-1-38L1-38L1-4L-1-4ZM-18-5L22-5L15 3L-13 3Z";

/// An animal that jumps: its parts from back to front, and the arc it makes at scale 1.
struct Leaper {
    shapes: &'static [(&'static str, u32)],
    eye: (f32, f32),
    span: f32,
    deep: f32,
    high: f32,
}

const JUMPING_DOLPHIN: Leaper = Leaper { shapes: &[(DOLPHIN, BEAST), (DOLPHIN_BELLY, BELLY), (DOLPHIN_FIN, BEAST)], eye: (32., 0.), span: 150., deep: 46., high: 80. };
const JUMPING_ORCA: Leaper = Leaper {
    shapes: &[(ORCA, 0x16242d), (ORCA_BELLY, 0xf4f8f8), (ORCA_PATCH, 0xf4f8f8), (ORCA_SADDLE, 0x7d929c), (ORCA_FIN, 0x0f1a21)],
    eye: (42., -1.),
    span: 190.,
    deep: 62.,
    high: 78.,
};
const JUMPING_HUMPBACK: Leaper = Leaper {
    shapes: &[(HUMPBACK, 0x34566a), (HUMPBACK_BELLY, 0xd3e0e3), (HUMPBACK_GROOVES, 0x8ea6af), (HUMPBACK_FLIPPER, 0xe3ecee)],
    eye: (46., 1.),
    span: 170.,
    deep: 96.,
    high: 84.,
};

/// What the messages in the bottles say.
const NOTES: &[&str] = &[
    "Een octopus heeft drie harten en blauw bloed.",
    "Het hart van een blauwe vinvis weegt zo'n 180 kilo. Dat is ongeveer een motorfiets.",
    "Dolfijnen slapen met één hersenhelft tegelijk. De andere helft houdt de wacht.",
    "Bij zeepaardjes zijn het de mannetjes die zwanger worden.",
    "Een Groenlandse haai kan waarschijnlijk meer dan 250 jaar oud worden.",
    "Zeeschildpadden keren vaak terug naar het strand waar ze geboren zijn om er zelf eieren te leggen.",
    "Ongeveer de helft van alle zuurstof op aarde wordt in zee gemaakt, vooral door piepklein plankton.",
    "Een zeester heeft geen hersenen en geen bloed. En toch komt hij er wel.",
    "Orka's zijn eigenlijk dolfijnen: de grootste die er zijn.",
    "Bultrugmannetjes zingen liederen die wel twintig minuten kunnen duren.",
    "Kwallen zwommen al rond lang voordat er dinosauriërs waren.",
    "Alle clownvissen worden als mannetje geboren. Sommige worden later vrouwtje.",
    "De langste gefilmde vlucht van een vliegende vis duurde 45 seconden.",
    "De Marianentrog is bijna 11 kilometer diep. De Mount Everest past er ruim in.",
    "Krabben proeven met hun poten.",
    "Van alle vissen heeft de reuzenmanta de grootste hersenen.",
    "Potvissen slapen rechtop, als drijvende boomstammen.",
    "Zeeotters houden elkaar soms bij de poot vast als ze slapen, zodat ze niet afdrijven.",
    "Groeten van de overkant. Het water is heerlijk.",
    "Drink even een glas water. Getekend, de zee.",
    "Adem in met de golf. Adem uit met de golf. Zo, dat was je pauze.",
    "Gezocht: de eigenaar van één linkerslipper, maat 43. Hij woont nu bij ons. De krabben",
    "Als je dit leest, ben je toe aan een wandeling.",
    "Beste vinder, ik had je iets belangrijks te vertellen, maar de inkt is ... blub.",
];

/// Height of the open view above the conversation, for `room` px between the title bar with the
/// header and the bottom of the window: generous in a tall window, a strip in a low one.
pub fn view_height(room: f32) -> f32 {
    ((room - 330.) * 0.6).clamp(64., 252.)
}

/// Room above the composer where the waves run up the beach.
pub fn shore_gap(window_height: f32) -> f32 {
    if window_height >= 700. { 58. } else { 30. }
}

/// The composer on the beach: its height with everything below it and `gap` above it. Measured by
/// the conversation, which lays it out after the sea has been painted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shore {
    height: f32,
    gap: f32,
}

impl Default for Shore {
    fn default() -> Self {
        Self { height: 122., gap: 58. }
    }
}

impl Global for Shore {}

impl Shore {
    /// Upper edge of the composer in a window of height `h`, and the room above it.
    fn place(self, h: f32) -> (f32, f32) {
        (h - MARGIN - self.height + self.gap, self.gap)
    }
}

/// An invisible layer that keeps the beach as high as the element it fills.
pub fn measure_shore(gap: f32) -> impl IntoElement {
    canvas(
        move |bounds, _, cx| {
            let shore = Shore { height: bounds.size.height.into(), gap };
            if cx.try_global::<Shore>() != Some(&shore) {
                // After this frame: the sea is told to paint again.
                cx.defer(move |cx| cx.set_global(shore));
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

fn shore(cx: &App) -> Shore {
    cx.try_global::<Shore>().copied().unwrap_or_default()
}

/// Local time in hours. `RUSTYMATTER_SEA_CLOCK=<hours>` fixes it, to test the sun.
fn clock() -> f32 {
    static FIXED: OnceLock<Option<f32>> = OnceLock::new();
    FIXED.get_or_init(|| std::env::var("RUSTYMATTER_SEA_CLOCK").ok()?.parse().ok()).unwrap_or_else(|| {
        let now = jiff::Zoned::now();
        f32::from(now.hour()) + f32::from(now.minute()) / 60.
    })
}

/// Place of the sun at `hour`: 0..1 across the opening and 0..1 from the horizon to the top of
/// the sky. `None` before sunrise. It keeps its evening place until midnight: it is always day here.
fn sun_at(hour: f32) -> Option<(f32, f32)> {
    let u = ((hour - SUNRISE) / (EVENING - SUNRISE)).min(1.);
    // An arc that starts on the horizon, is highest in the afternoon and comes down to 0.6.
    (u >= 0.).then(|| (0.08 + 0.68 * u, 0.8 * (u * TAU / 4. * 1.46).sin()))
}

/// Where the scene is not covered, in window coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opening {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Opening {
    fn horizon(&self) -> f32 {
        self.top + (self.bottom - self.top) * 0.48
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Dolphin,
    Whale,
    Boat,
    Gulls,
    Fish,
    Orca,
    Humpback,
    Greenpeace,
    SeaShepherd,
}

impl Kind {
    fn is_boat(self) -> bool {
        matches!(self, Kind::Boat | Kind::Greenpeace | Kind::SeaShepherd)
    }
}

#[derive(Clone, Copy, Debug)]
struct Visitor {
    kind: Kind,
    /// Sea time at which it appears and how long it stays.
    start: f32,
    lasts: f32,
    /// 1 to the right, -1 to the left.
    dir: f32,
    /// 0..1 across the opening.
    at: f32,
    /// 0..1 from the horizon to the bottom of the opening.
    depth: f32,
    scale: f32,
}

/// A turtle that crosses the beach, between the water and one of its sides.
#[derive(Clone, Copy, Debug)]
struct Turtle {
    start: f32,
    lasts: f32,
    /// The side: 1 right, -1 left.
    dir: f32,
    /// How far from that side it leaves or enters the water, as a part of the beach.
    far: f32,
    leaves_sea: bool,
}

/// A bottle with a message, washed ashore.
#[derive(Clone, Copy, Debug)]
struct Bottle {
    start: f32,
    /// When it goes back into the sea; not while it is being read.
    leaves: f32,
    /// 0..1 across the opening.
    at: f32,
    note: &'static str,
}

impl Bottle {
    /// 0 on the beach, 1 out of sight in the water.
    fn away(&self, t: f32) -> f32 {
        let ease = |v: f32| {
            let v = v.clamp(0., 1.);
            v * v * (3. - 2. * v)
        };
        (1. - ease((t - self.start) / 7.)).max(ease((t - self.leaves) / 6.))
    }

    fn spot(&self, t: f32, opening: Opening, (composer, gap): (f32, f32)) -> (f32, f32) {
        let away = self.away(t);
        let x = opening.left + (opening.right - opening.left) * self.at + away * 60.;
        (x, composer - gap * 0.3 - away * gap * 0.6 + away.min(0.3) * 6. * (t * 1.6).sin())
    }
}

pub struct Sea {
    opening: Opening,
    beach: bool,
    /// Seconds the sea has moved; stands still while paused, so it continues where it was.
    time: f32,
    last: Instant,
    visitors: Vec<Visitor>,
    next_visit: f32,
    visits: u32,
    turtle: Option<Turtle>,
    next_turtle: f32,
    bottle: Option<Bottle>,
    next_bottle: f32,
    /// The message being read, and where its bottle lies.
    note: Option<(&'static str, f32)>,
    seed: u32,
    ticked: bool,
    ticker: Option<Task<()>>,
}

impl Sea {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.observe_global::<Shore>(|_, cx| cx.notify()).detach();
        let mut sea = Self::calm();
        // Not the same animal first every time.
        if fixed_pause().is_none() {
            sea.visits = sea.seed % 12;
        }
        sea
    }

    fn calm() -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos()) | 1;
        Self { opening: Opening::default(), beach: false, time: 0., last: Instant::now(), visitors: Vec::new(), next_visit: FIRST_VISIT, visits: 0, turtle: None, next_turtle: FIRST_TURTLE, bottle: None, next_bottle: FIRST_BOTTLE, note: None, seed, ticked: false, ticker: None }
    }

    /// Called by the shell on every render, just before the scene itself renders.
    /// `beach`: there is a composer to put on it.
    pub fn sync(&mut self, opening: Opening, beach: bool, moving: bool, cx: &mut Context<Self>) {
        self.opening = opening;
        self.beach = beach;
        if moving == self.ticker.is_some() {
            return;
        }
        self.last = Instant::now();
        self.ticker = moving.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    let Ok(fps) = this.update(cx, |this, _| this.fps()) else { break };
                    cx.background_executor().timer(Duration::from_micros(1_000_000 / fps)).await;
                    if this.update(cx, |this, cx| this.step(cx)).is_err() {
                        break;
                    }
                }
            })
        });
    }

    /// A click at `to`: a flying fish jumps out of the water there (not out of the sky, and not
    /// while the sea stands still).
    pub fn click(&mut self, to: Point<Pixels>, cx: &mut Context<Self>) {
        if self.ticker.is_some() && self.leap(to.x.into(), to.y.into()) {
            // Not only at the next slow frame: the next render starts a new ticker.
            self.ticker = None;
            cx.notify();
        }
    }

    fn leap(&mut self, x: f32, y: f32) -> bool {
        let o = self.opening;
        let horizon = o.horizon();
        let fish = self.visitors.iter().filter(|v| v.kind == Kind::Fish).count();
        if y <= horizon || y > o.bottom || o.right <= o.left || fish >= MAX_FISH {
            return false;
        }
        let (at, depth) = ((x - o.left) / (o.right - o.left), (y - horizon) / (o.bottom - horizon));
        // Towards the open side.
        let dir = if at < 0.5 { 1. } else { -1. };
        self.visitors.push(Visitor { kind: Kind::Fish, start: self.time, lasts: 1.7, dir, at, depth, scale: 0.45 + 0.5 * depth });
        true
    }

    /// Where a bottle can be clicked in a window of height `h`.
    pub fn bottle(&self, h: f32, cx: &App) -> Option<Bounds<Pixels>> {
        let bottle = self.bottle.filter(|b| self.beach && b.away(self.time) < 0.6)?;
        let (x, y) = bottle.spot(self.time, self.opening, shore(cx).place(h));
        Some(Bounds::new(at(x - 24., y - 14.), size(px(48.), px(28.))))
    }

    pub fn open_bottle(&mut self, cx: &mut Context<Self>) {
        if let Some(b) = &mut self.bottle {
            b.leaves = f32::MAX;
            self.note = Some((b.note, b.at));
            cx.notify();
        }
    }

    /// Puts the message away; the bottle floats off. Whether there was one.
    pub fn close_note(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.note.take().is_some();
        if open {
            if let Some(b) = &mut self.bottle {
                b.leaves = self.time + 1.;
            }
            cx.notify();
        }
        open
    }

    /// The message being read, with the middle of its bottle and the upper edge of the beach's
    /// lower block in a window of height `h`.
    pub fn note(&self, h: f32, cx: &App) -> Option<(&'static str, f32, f32)> {
        let (note, at) = self.note.filter(|_| self.beach)?;
        let (composer, gap) = shore(cx).place(h);
        Some((note, self.opening.left + (self.opening.right - self.opening.left) * at, composer - gap))
    }

    /// Whether the sea moved since the last call: the reason for this frame, or one of them.
    pub fn take_tick(&mut self) -> bool {
        std::mem::take(&mut self.ticked)
    }

    fn fps(&self) -> u64 {
        if self.visitors.iter().any(|v| !v.kind.is_boat()) { LIVELY_FPS } else { CALM_FPS }
    }

    fn step(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        // After a stall (sleep, a long frame) the sea goes on without a jump.
        self.advance((now - self.last).as_secs_f32().min(0.2));
        self.last = now;
        self.ticked = true;
        cx.notify();
    }

    /// Seconds until the next visitor, bottle or turtle.
    fn pause(&mut self, every: std::ops::Range<f32>) -> f32 {
        fixed_pause().unwrap_or_else(|| every.start + (every.end - every.start) * self.random())
    }

    fn advance(&mut self, dt: f32) {
        self.time += dt;
        let t = self.time;
        self.visitors.retain(|v| t < v.start + v.lasts + 1.);
        if t >= self.next_visit {
            const TURNS: [Kind; 12] = [
                Kind::Dolphin,
                Kind::Orca,
                Kind::Greenpeace,
                Kind::Humpback,
                Kind::Gulls,
                Kind::Whale,
                Kind::Boat,
                Kind::Orca,
                Kind::Dolphin,
                Kind::SeaShepherd,
                Kind::Humpback,
                Kind::Gulls,
            ];
            self.invite(TURNS[self.visits as usize % TURNS.len()]);
            self.visits += 1;
            self.next_visit = t + self.pause(VISIT_EVERY);
        }
        if self.turtle.is_some_and(|c| t > c.start + c.lasts) {
            self.turtle = None;
            self.next_turtle = t + self.pause(TURTLE_EVERY);
        }
        if self.turtle.is_none() && self.beach && t >= self.next_turtle.min(fixed_pause().unwrap_or(f32::MAX)) {
            let (dir, far) = (if self.random() < 0.5 { 1. } else { -1. }, 0.22 + 0.25 * self.random());
            // At a turtle's pace.
            let lasts = ((self.opening.right - self.opening.left) * far + 30.) / 17.;
            self.turtle = Some(Turtle { start: t, lasts, dir, far, leaves_sea: self.random() < 0.5 });
        }
        if self.note.is_none() && self.bottle.is_some_and(|b| t > b.leaves + 6.) {
            self.bottle = None;
            self.next_bottle = t + self.pause(BOTTLE_EVERY);
        }
        if self.bottle.is_none() && self.beach && t >= self.next_bottle.min(fixed_pause().unwrap_or(f32::MAX)) {
            let note = NOTES[(self.random() * NOTES.len() as f32) as usize % NOTES.len()];
            self.bottle = Some(Bottle { start: t, leaves: t + 150., at: 0.12 + 0.72 * self.random(), note });
        }
    }

    fn invite(&mut self, kind: Kind) {
        let dir = if self.random() < 0.5 { 1. } else { -1. };
        let at = 0.3 + 0.4 * self.random();
        let one = Visitor { kind, start: self.time, lasts: 0., dir, at, depth: 0., scale: 1. };
        match kind {
            Kind::Dolphin => {
                let pod = if self.random() < 0.4 { 3 } else { 2 };
                for i in 0..pod {
                    let i = i as f32;
                    self.visitors.push(Visitor { start: self.time + i * 0.42, lasts: 2.1, at: at - dir * i * 0.07, depth: 0.72 - 0.1 * (i % 2.), scale: 0.8 - 0.09 * i, ..one });
                }
            }
            Kind::Orca => {
                for i in 0..2 {
                    let i = i as f32;
                    self.visitors.push(Visitor { start: self.time + i * 0.7, lasts: 2.7, at: at - dir * i * 0.12, depth: 0.7 - 0.14 * i, scale: 0.95 - 0.2 * i, ..one });
                }
            }
            Kind::Humpback => self.visitors.push(Visitor { lasts: 3.4, depth: 0.66, scale: 1.05, ..one }),
            Kind::Greenpeace | Kind::SeaShepherd => self.visitors.push(Visitor { lasts: 110., depth: 0.05, ..one }),
            Kind::Whale => self.visitors.push(Visitor { lasts: 9., depth: 0.6, ..one }),
            Kind::Boat => self.visitors.push(Visitor { lasts: 120., depth: 0.02, ..one }),
            Kind::Gulls => self.visitors.push(Visitor { lasts: 24., ..one }),
            Kind::Fish => {}
        }
    }

    /// 0..1, xorshift: good enough to choose a place on the sea.
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// `RUSTYMATTER_SEA_VISITS=<seconds>` fixes the time between visitors, to test them.
fn fixed_pause() -> Option<f32> {
    static FIXED: OnceLock<Option<f32>> = OnceLock::new();
    *FIXED.get_or_init(|| std::env::var("RUSTYMATTER_SEA_VISITS").ok()?.parse().ok())
}

impl Render for Sea {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shore = self.beach.then(|| shore(cx));
        let (turtle, bottle) = (self.turtle, self.bottle);
        let (opening, time, visitors) = (self.opening, self.time, self.visitors.clone());
        canvas(|_, _, _| {}, move |bounds, _, window, cx| {
            let scene = Scene::new(bounds, opening, shore, time);
            scene.paint(&visitors, window, cx);
            if let Some(turtle) = &turtle {
                scene.paint_turtle(turtle, window);
            }
            if let Some(bottle) = &bottle {
                scene.paint_bottle(bottle, window);
            }
        }).absolute().inset_0()
    }
}

/// One frame of the scene.
struct Scene {
    w: f32,
    h: f32,
    horizon: f32,
    opening: Opening,
    /// Upper edge of the composer and the room above it, when there is a beach.
    shore: Option<(f32, f32)>,
    sun: Option<(f32, f32)>,
    t: f32,
}

impl Scene {
    fn new(bounds: Bounds<Pixels>, opening: Opening, shore: Option<Shore>, t: f32) -> Self {
        let (w, h, horizon) = (bounds.size.width.into(), f32::from(bounds.size.height), opening.horizon());
        let sun = sun_at(clock()).map(|(x, up)| (opening.left + (opening.right - opening.left) * x, horizon - (horizon - opening.top) * up));
        let shore = shore.map(|s| s.place(h));
        Self { w, h, horizon, opening, shore, sun, t }
    }

    fn row_y(&self, row: usize) -> f32 {
        self.horizon + (self.h - self.horizon) * nearness(row).powf(1.9)
    }

    /// Height of the water at `x` in `row`: three slow sines, bigger and longer up close.
    fn wave(&self, row: usize, x: f32) -> f32 {
        let (p, i, t) = (nearness(row), row as f32, self.t);
        let (long, high) = (38. + 430. * p, 0.5 + 10. * p);
        let swell = (x / long * TAU + t * (0.55 + 0.12 * i.sin()) + i * 2.1).sin() * 0.6
            + (x / long * 2.3 * TAU - t * 0.42 + i * 1.3).sin() * 0.25
            + (x / long * 0.43 * TAU + t * 0.3 + i).sin() * 0.4;
        self.row_y(row) + high * swell
    }

    /// The row of waves something at `depth` (0 the horizon, 1 the bottom of the opening) is
    /// painted after: the next row covers what is below [`Self::surface`].
    fn row_at(&self, depth: f32) -> usize {
        let y = self.horizon + (self.opening.bottom - self.horizon) * depth;
        (0..ROWS - 2).min_by(|a, b| (self.surface(*a) - y).abs().total_cmp(&(self.surface(*b) - y).abs())).unwrap_or(0)
    }

    /// The water line for what is painted after `row`.
    fn surface(&self, row: usize) -> f32 {
        self.row_y(row + 1)
    }

    /// How many rows of waves reach into the opening.
    fn open_rows(&self) -> usize {
        // With a beach the upper half of the sheet is clearer, and the waves go on behind it.
        let end = self.waterline().map_or(self.opening.bottom + 14., |line| self.opening.bottom + 14. + (line - self.opening.bottom - 14.).max(0.) * 0.3);
        (0..ROWS).find(|row| self.row_y(*row) > end).map_or(ROWS, |row| row + 1)
    }

    /// Where the sand starts.
    fn waterline(&self) -> Option<f32> {
        self.shore.map(|(composer, gap)| composer - gap * 0.72)
    }

    fn paint(&self, visitors: &[Visitor], window: &mut Window, cx: &mut App) {
        if self.w < 1. || self.h <= self.horizon {
            return;
        }
        self.paint_sky(window);
        for v in visitors.iter().filter(|v| v.kind == Kind::Gulls) {
            self.paint_gulls(v, window);
        }
        // Under the sheet with the messages the waves would hardly show: still water there, which
        // saves more than half of the work.
        let rows = self.open_rows();
        let deep = self.row_y(rows - 1);
        let still = Bounds::new(at(0., deep), size(px(self.w), px(self.h - deep)));
        window.paint_quad(fill(still, linear_gradient(180., linear_color_stop(water_color(nearness(rows - 1)), 0.), linear_color_stop(rgb(WATER[1]), 1.))));
        for row in 0..rows {
            self.paint_row(row, window);
            // Between two rows: the nearer water covers what is still under the surface.
            for v in visitors.iter().filter(|v| v.kind != Kind::Gulls && self.row_at(v.depth) == row) {
                match v.kind {
                    Kind::Dolphin => self.paint_leaper(v, &JUMPING_DOLPHIN, window),
                    Kind::Orca => self.paint_leaper(v, &JUMPING_ORCA, window),
                    Kind::Humpback => self.paint_leaper(v, &JUMPING_HUMPBACK, window),
                    Kind::Greenpeace | Kind::SeaShepherd => self.paint_ship(v, window, cx),
                    Kind::Whale => self.paint_whale(v, window),
                    Kind::Boat => self.paint_boat(v, window),
                    Kind::Fish => self.paint_fish(v, window),
                    Kind::Gulls => {}
                }
            }
        }
        self.paint_beach(window);
    }

    fn paint_sky(&self, window: &mut Window) {
        let sky = Bounds::new(at(0., 0.), size(px(self.w), px(self.horizon + 3.)));
        window.paint_quad(fill(sky, linear_gradient(180., linear_color_stop(rgb(SKY[0]), 0.), linear_color_stop(rgb(SKY[1]), 1.))));
        if let Some((x, y)) = self.sun {
            self.paint_sun(x, y, window);
        }
        for i in 0..4 {
            let c = i as f32;
            let x = (noise(c + 2.) * self.w + self.t * (4.5 + 1.3 * c) + c * self.w * 0.27).rem_euclid(self.w + 240.) - 120.;
            let y = self.horizon - (self.horizon - self.opening.top) * (0.28 + 0.14 * c);
            let mut cloud = filled();
            for (dx, dy, ry) in [(-36., 0., 6.), (-12., -4., 10.), (12., -4., 10.), (36., 0., 6.)] {
                ellipse(&mut cloud, x + dx, y + dy, 26., ry);
            }
            paint(cloud, tint(0xffffff, 0.42), window);
        }
    }

    fn paint_sun(&self, x: f32, y: f32, window: &mut Window) {
        let r = ((self.horizon - self.opening.top) * 0.15).clamp(8., 18.);
        let sun = Bounds::new(at(x - r, y - r), size(px(2. * r), px(2. * r)));
        let halo = |blur: f32, spread: f32, alpha: f32| BoxShadow { color: tint(GLOW, alpha), offset: point(px(0.), px(0.)), blur_radius: px(blur), spread_radius: px(spread), inset: false };
        window.paint_drop_shadows(sun, px(r).into(), &[halo(r * 2.4, r * 1.6, 0.4), halo(r, r * 0.4, 0.4)]);
        window.paint_quad(fill(sun, rgb(SUN)).corner_radii(px(r)));
    }

    fn paint_row(&self, row: usize, window: &mut Window) {
        let p = nearness(row);
        // Long waves need few points; the curve through them stays smooth.
        let step = (6. + 24. * p).max(self.w / 160.);
        let crest: Vec<(f32, f32)> = (0..=(self.w / step).ceil() as usize + 1).map(|i| i as f32 * step).map(|x| (x, self.wave(row, x))).collect();
        let end = crest.last().map_or(self.w, |c| c.0);
        // Down to just under the highest crest of the next row, which covers the seam.
        let floor = if row + 1 < ROWS { self.row_y(row + 1) + 1.4 * (0.5 + 10. * nearness(row + 1)) + 1. } else { self.h + 1. };
        let mut water = filled();
        water.move_to(at(0., crest[0].1));
        smooth(&mut water, crest.iter().copied());
        water.line_to(at(end, floor));
        water.line_to(at(0., floor));
        water.close();
        paint(water, water_color(p), window);

        let thick = 0.7 + 1.2 * p;
        let mut foam = filled();
        foam.move_to(at(0., crest[0].1));
        smooth(&mut foam, crest.iter().copied());
        foam.line_to(at(end, crest[crest.len() - 1].1 + thick));
        smooth(&mut foam, crest.iter().rev().map(|c| (c.0, c.1 + thick)));
        foam.close();
        paint(foam, tint(0xffffff, 0.1 + 0.14 * p), window);

        // The sun on the water, flickering slowly; stronger as it gets higher.
        let Some((sun_x, sun_y)) = self.sun else { return };
        let strong = ((self.horizon - sun_y) / 20.).clamp(0., 1.);
        let spread = 22. + (self.row_y(row) - self.horizon) * 0.55;
        let mut glints = filled();
        let mut any = false;
        for i in 0..6 {
            let (r, i) = (row as f32, i as f32);
            let shine = (self.t * (0.7 + noise(r * 9. + i)) + i * 2. + r * 3.).sin();
            if shine > 0.05 {
                let x = sun_x + (noise(r * 7. + i) - 0.5) * 2. * spread;
                let (half, high) = ((5. + 22. * p) * shine, 0.6 + p);
                let y = self.wave(row, x) + 2. + 3. * p;
                ellipse(&mut glints, x, y, half, high);
                any = true;
            }
        }
        if any {
            paint(glints, tint(GLOW, 0.7 * strong * (1. - 0.7 * p)), window);
        }
    }

    fn across(&self, v: &Visitor) -> f32 {
        self.opening.left + (self.opening.right - self.opening.left) * v.at
    }

    /// Something that jumps out of the water in an arc and dives back in.
    fn paint_leaper(&self, v: &Visitor, body: &Leaper, window: &mut Window) {
        let age = self.t - v.start;
        if age < 0. {
            return;
        }
        let u = age / v.lasts;
        let (surface, s) = (self.surface(self.row_at(v.depth)), v.scale);
        // Deep enough to be out of sight at both ends of the jump.
        let (span, deep) = (body.span * s, body.deep * s);
        let rise = ((self.opening.bottom - self.horizon) * 0.8).min(body.high).min((surface - self.opening.top) * 0.8 / s) * s + deep;
        let x = |u: f32| self.across(v) + v.dir * span * (u - 0.5);
        if u <= 1. {
            let y = surface + deep - rise * 4. * u * (1. - u);
            let (sin, cos) = (-rise * 4. * (1. - 2. * u)).atan2(span).sin_cos();
            let k = s * 0.86;
            let place = |px: f32, py: f32| at(x(u) + v.dir * k * (px * cos - py * sin), y + k * (px * sin + py * cos));
            // Big bodies reach further down than the next row of water covers.
            let above = ContentMask { bounds: Bounds::new(at(0., 0.), size(px(self.w), px(surface + 12.))) };
            window.with_content_mask(Some(above), |window| {
                for (shape, color) in body.shapes {
                    paint(trace(shape, place), rgb(*color), window);
                }
                let eye = place(body.eye.0, body.eye.1);
                let mut dot = filled();
                ellipse(&mut dot, eye.x.into(), eye.y.into(), 1.8 * k, 1.8 * k);
                paint(dot, rgb(0x0a1a22), window);
            });
        }
        let big = s * body.span / 150.;
        splash(x(0.1), surface - 3., (age - 0.15) / 0.9, big * 0.7, window);
        splash(x(0.9), surface - 3., (age - v.lasts * 0.88) / big.max(1.), big, window);
    }

    fn paint_fish(&self, v: &Visitor, window: &mut Window) {
        let age = self.t - v.start;
        let u = age / v.lasts;
        let (surface, s) = (self.surface(self.row_at(v.depth)), v.scale);
        let (span, deep) = (250. * s, 24. * s);
        let rise = (74. * s).min((surface - self.opening.top) * 0.8) + deep;
        let x = |u: f32| self.across(v) + v.dir * span * u;
        if (0. ..=1.).contains(&u) {
            let y = surface + deep - rise * 4. * u * (1. - u);
            let (sin, cos) = (-rise * 4. * (1. - 2. * u)).atan2(span).sin_cos();
            let place = |px: f32, py: f32| at(x(u) + v.dir * s * (px * cos - py * sin), y + s * (px * sin + py * cos));
            // The wings open as it leaves the water and tremble while it glides.
            let open = (u * 6.).min((1. - u) * 6.).min(1.) * (0.9 + 0.14 * (self.t * 38.).sin());
            paint(trace(FISH_WING, |px, py| place(px + 7., py * open * 0.85)), tint(WING, 0.6), window);
            paint(trace(FLYING_FISH, place), rgb(FISH), window);
            paint(trace(FISH_BELLY, place), rgb(BELLY), window);
            paint(trace(FISH_WING, |px, py| place(px, py * open)), tint(WING, 0.92), window);
            let eye = place(26., -1.5);
            let mut dot = filled();
            ellipse(&mut dot, eye.x.into(), eye.y.into(), 1.9 * s, 1.9 * s);
            paint(dot, rgb(0x0a1a22), window);
        }
        splash(x(0.06), surface - 2., age / 0.8, s * 0.8, window);
        splash(x(0.94), surface - 2., (age - v.lasts * 0.93) / 0.9, s * 0.7, window);
    }

    /// The edge of the water on the sand when it has come `reach` px up the beach.
    fn swash(&self, line: f32, reach: f32) -> Vec<(f32, f32)> {
        let step = 44.;
        (0..=(self.w / step).ceil() as usize + 1)
            .map(|i| i as f32 * step)
            .map(|x| (x, line + reach + (x / 330. * TAU + self.t * 0.13).sin() * 2.6 + (x / 143. * TAU - self.t * 0.09).sin() * 1.7))
            .collect()
    }

    /// The sand around the composer, the waves that run up to it, shells and crabs.
    fn paint_beach(&self, window: &mut Window) {
        let (Some(line), Some((composer, gap))) = (self.waterline(), self.shore) else { return };
        // The sea gets shallow towards the sand.
        let shallows = 90f32.min(line - self.horizon);
        let shelf = Bounds::new(at(0., line - shallows), size(px(self.w), px(shallows + 1.)));
        window.paint_quad(fill(shelf, linear_gradient(180., linear_color_stop(tint(SHALLOW, 0.), 0.), linear_color_stop(rgb(SHALLOW), 1.))));
        let sand = Bounds::new(at(0., line), size(px(self.w), px(self.h - line)));
        window.paint_quad(fill(sand, linear_gradient(180., linear_color_stop(rgb(SAND[0]), 0.), linear_color_stop(rgb(SAND[1]), 1.))));

        // Up the beach in a third of the time, and slowly back.
        let q = (self.t / SWASH).fract();
        let ease = |v: f32| v * v * (3. - 2. * v);
        let out = if q < 0.36 { ease(q / 0.36) } else { 1. - ease((q - 0.36) / 0.64) };
        let (near, far) = (gap * 0.16, gap * 0.62);
        let below = |edge: &[(f32, f32)]| {
            let mut area = filled();
            area.move_to(at(0., line));
            smooth(&mut area, edge.iter().copied());
            area.line_to(at(edge[edge.len() - 1].0, line));
            area.close();
            area
        };
        paint(below(&self.swash(line, far + 3.)), tint(WET, 0.5), window);
        self.paint_shells(composer, window);
        let edge = self.swash(line, near + (far - near) * out);
        let film = linear_gradient(180., linear_color_stop(rgb(SHALLOW), 0.), linear_color_stop(tint(SHALLOW, 0.42), 1.));
        paint(below(&edge), film, window);
        for (back, thick, alpha) in [(0., 2.6, 0.9), (gap * 0.17, 1.3, 0.4)] {
            let mut foam = filled();
            foam.move_to(at(0., edge[0].1 - back));
            smooth(&mut foam, edge.iter().map(|c| (c.0, c.1 - back)));
            // Thicker here and thinner there, like real foam.
            smooth(&mut foam, edge.iter().rev().map(|c| (c.0, c.1 - back + thick * (1. + 0.6 * (c.0 / 61. + self.t * 0.2).sin()))));
            foam.close();
            paint(foam, tint(0xffffff, alpha), window);
        }

        // One crab lives above the writing, the others below it.
        let crabs = if self.opening.right - self.opening.left < 600. { 2 } else { 3 };
        for i in 0..crabs {
            let y = if i == 1 { composer - 9. } else { self.h - 13. - i as f32 * 2. };
            self.paint_crab(i as f32, y, window);
        }
    }

    fn paint_shells(&self, composer: f32, window: &mut Window) {
        let (left, width) = (self.opening.left, self.opening.right - self.opening.left);
        let bottom = self.h - 30.;
        // A line drawn with a finger, to write on.
        for (down, color) in [(1.3, tint(0xffffff, 0.75)), (0., tint(0x9c7a45, 0.6))] {
            let mut groove = PathBuilder::stroke(px(1.8));
            let (from, to) = (left + 34., left + width - 34.);
            let points = (0..=12).map(|i| (from + (to - from) * i as f32 / 12., self.h - 37. + down + (noise(i as f32 + 70.) - 0.5) * 3.));
            groove.move_to(at(from, self.h - 37. + down + (noise(70.) - 0.5) * 3.));
            smooth(&mut groove, points);
            paint(groove, color, window);
        }
        for i in 0..(width / 16.) as usize {
            let i = i as f32;
            let y = if i % 3. == 0. { composer - 9. * noise(i + 60.) } else { bottom + 28. * noise(i + 60.) };
            // Quads: far cheaper than paths.
            let grain = Bounds::new(at(left + width * noise(i + 11.), y), size(px(2.), px(1.5)));
            window.paint_quad(fill(grain, tint(0xa98d5a, 0.45)).corner_radii(px(0.75)));
        }
        let mut ribs = PathBuilder::stroke(px(0.7));
        for (tone, color) in [0xf6b8a4, 0xfdf6ec, 0xd9b3cc].into_iter().enumerate() {
            let mut shells = filled();
            for i in 0..((width / 330.) as usize).clamp(1, 5) {
                let n = (i * 3 + tone) as f32;
                let x = left + 14. + (width - 28.) * ((n + 0.2 + 0.6 * noise(n + 5.)) / (((width / 330.) as usize).clamp(1, 5) * 3) as f32);
                let y = if tone == 1 && i % 2 == 0 { composer - 4. } else { bottom + 8. + 14. * noise(n + 21.) };
                let (sin, cos) = ((noise(n + 33.) - 0.5) * 1.6).sin_cos();
                let k = 0.62 + 0.3 * noise(n + 44.);
                let place = |px: f32, py: f32| at(x + k * (px * cos - py * sin), y + k * (px * sin + py * cos));
                trace_into(&mut shells, SHELL, place);
                for top in [-5., -1.8, 1.8, 5.] {
                    ribs.move_to(place(top * 0.2, 5.));
                    ribs.line_to(place(top, -7. + top.abs() * 0.25));
                }
            }
            paint(shells, rgb(color), window);
        }
        paint(ribs, tint(0x8a6a55, 0.55), window);
    }

    /// Digs itself out somewhere, walks a little, stands still, and digs itself in again.
    fn paint_crab(&self, i: f32, y: f32, window: &mut Window) {
        const OUT: f32 = 1.6;
        const HIDDEN: f32 = 5.;
        let period = 25. + 4. * i;
        let turn = self.t / period + i * 0.37 + 0.12;
        let (k, f) = (turn.floor(), turn.fract() * period);
        let width = self.opening.right - self.opening.left;
        let home = self.opening.left + width * (0.1 + 0.8 * noise(k * 3. + i * 17.));
        let trip = (noise(k * 5. + i * 7.) - 0.5) * 190.;
        let ease = |v: f32| v * v * (3. - 2. * v);
        // Down into the sand from here on.
        let dig = period - HIDDEN - OUT;
        let bury = if f < OUT { 1. - f / OUT } else { ((f - dig) / OUT).clamp(0., 1.) };
        let go = ((f - OUT - 1.5) / 6.).clamp(0., 1.);
        let x = (home + trip * ease(go)).clamp(self.opening.left + 24., (self.opening.right - 24.).max(self.opening.left + 24.));
        let digging = bury > 0. && bury < 1.;
        let walking = digging || (go > 0. && go < 1.);
        let step = if walking { self.t * 11. } else { 0. };
        let ground = y + 7.;
        // The heap it leaves behind blows away slowly.
        let heap = if f < OUT + 4. { (1. - (f - OUT).max(0.) / 4.).min(f / 0.3) } else { ((f - dig) / 0.5).min((period - f) / 3.) }.clamp(0., 1.);
        if bury < 1. {
            let above = ContentMask { bounds: Bounds::new(at(0., 0.), size(px(self.w), px(ground))) };
            window.with_content_mask(Some(above), |window| self.paint_crab_at(i, x, y + bury * 20. - if walking && !digging { step.sin().abs() } else { 0. }, step, walking, window));
        }
        if heap > 0. {
            let mut sand = filled();
            ellipse(&mut sand, x, ground, 15., 3.6);
            paint(sand, tint(HEAP, heap), window);
        }
        if digging {
            for n in 0..8 {
                let n = n as f32;
                let q = (self.t * 1.7 + noise(n)).fract();
                let side = if n % 2. == 0. { 1. } else { -1. };
                let grain = Bounds::new(at(x + side * (7. + 17. * q), ground - (9. + 9. * noise(n + 4.)) * 4. * q * (1. - q)), size(px(2.2), px(2.)));
                window.paint_quad(fill(grain, rgb(HEAP)).corner_radii(px(1.)));
            }
        }
    }

    fn paint_crab_at(&self, i: f32, x: f32, y: f32, step: f32, walking: bool, window: &mut Window) {
        let mut legs = PathBuilder::stroke(px(1.5));
        for side in [-1., 1.] {
            for n in 0..3 {
                let n = n as f32;
                let lift = if walking { (step + n * 2.1 + side).sin() * 1.6 } else { 0. };
                legs.move_to(at(x + side * (4. + n), y + 0.5));
                legs.line_to(at(x + side * (9. + n * 1.6), y - 1. + n * 1.6));
                legs.line_to(at(x + side * (10.5 + n * 1.2) + lift * 0.6, y + 4.5 + n * 0.6 - lift.max(0.)));
            }
            // Arms, and a wave of the claws now and then.
            legs.move_to(at(x + side * 6., y - 2.));
            legs.line_to(at(x + side * 10.5, y - 5.));
            legs.move_to(at(x + side * 2.4, y - 4.));
            legs.line_to(at(x + side * 2.8, y - 8.));
        }
        paint(legs, rgb(0xb8452f), window);
        let wave = if walking { 0. } else { (self.t * 3. + i).sin().max(0.) * 2. };
        let mut body = filled();
        ellipse(&mut body, x, y - 1., 8., 5.);
        for side in [-1., 1.] {
            ellipse(&mut body, x + side * 11.5, y - 7.5 - wave, 3.4, 2.8);
        }
        paint(body, rgb(CRAB), window);
        for side in [-1., 1.] {
            let eye = Bounds::new(at(x + side * 2.8 - 1.3, y - 9.8), size(px(2.6), px(2.6)));
            window.paint_quad(fill(eye, rgb(0x2a1512)).corner_radii(px(1.3)));
        }
    }

    /// A turtle on its way over the beach, seen from the side, with its tracks.
    fn paint_turtle(&self, turtle: &Turtle, window: &mut Window) {
        let (Some(line), Some((composer, _))) = (self.waterline(), self.shore) else { return };
        let u = (self.t - turtle.start) / turtle.lasts;
        if !(0. ..=1.).contains(&u) {
            return;
        }
        // 0 in the sea, 1 past the side of the beach.
        let along = |u: f32| if turtle.leaves_sea { u } else { 1. - u };
        let edge = if turtle.dir > 0. { self.opening.right + 30. } else { self.opening.left - 30. };
        let from = edge - turtle.dir * (self.opening.right - self.opening.left) * turtle.far;
        let spot = |u: f32| {
            let p = along(u);
            (from + (edge - from) * p, line - 6. + (composer - 7. - line) * (p * 2.5).min(1.))
        };
        let (x, y) = spot(u);
        let dir = if turtle.leaves_sea { turtle.dir } else { -turtle.dir };
        // It appears from, or vanishes in, the shallow water.
        let seen = (along(u) * 14.).min(1.);
        for n in 1..14 {
            let back = u - n as f32 * 8. / ((edge - from).abs().max(1.));
            if back > 0. && along(back) > 0.09 {
                let (tx, ty) = spot(back);
                let print = Bounds::new(at(tx - 2.5, ty + if n % 2 == 0 { 5. } else { 8.5 }), size(px(4.), px(1.8)));
                window.paint_quad(fill(print, tint(0x9c8150, 0.5 * (1. - n as f32 / 14.))).corner_radii(px(0.9)));
            }
        }
        let stride = (self.t * 3.4).sin();
        let place = |px: f32, py: f32| at(x + dir * px, y + py + stride.abs() * -0.8);
        for (hip, phase, long) in [(11., 1., 12.), (-10., -1., 8.)] {
            let swing = stride * phase * 5.;
            let mut flipper = PathBuilder::stroke(px(4.2));
            flipper.move_to(place(hip, 3.));
            flipper.curve_to(place(hip + swing - 2., 8.5), place(hip + long * 0.4, 5.));
            paint(flipper, tint(0x86a765, seen), window);
        }
        let mut head = filled();
        let c = place(22., -1.5 + stride * 0.6);
        ellipse(&mut head, c.x.into(), c.y.into(), 6., 4.4);
        paint(head, tint(0x9dbd78, seen), window);
        paint(trace("M-17 5C-19-7-8-13 1-13C11-13 19-6 18 5Z", place), tint(0x4f7a4c, seen), window);
        paint(trace("M-9-3L-3-10L4-10L8-3L3 2L-5 2ZM-16 1L-11-1L-8 3L-15 4ZM10-1L16 0L16 4L7 3Z", place), tint(0x6f9d5f, seen), window);
        let eye = place(24., -2.5 + stride * 0.6);
        window.paint_quad(fill(Bounds::new(eye - point(px(1.), px(1.)), size(px(2.), px(2.))), tint(0x14210f, seen)).corner_radii(px(1.)));
    }

    fn paint_bottle(&self, bottle: &Bottle, window: &mut Window) {
        let Some(shore) = self.shore else { return };
        let away = bottle.away(self.t);
        let (x, y) = bottle.spot(self.t, self.opening, shore);
        let seen = ((1. - away) * 4.).clamp(0., 1.);
        let (sin, cos) = (-0.32 + away.min(0.4) * (self.t * 1.9).sin()).sin_cos();
        let place = |px: f32, py: f32| at(x + px * cos - py * sin, y + px * sin + py * cos);
        paint(trace("M-17-6Q-19-6-19-4L-19 4Q-19 6-17 6L4 6C9 6 9 2.5 13 2.5L18 2.5L18-2.5L13-2.5C9-2.5 9-6 4-6Z", place), tint(0x5fae93, 0.72 * seen), window);
        paint(trace("M-14-3.4L2-3.4L2 3.4L-14 3.4Z", place), tint(0xfdf3d6, seen), window);
        paint(trace("M-7-3.6L-4.6-3.6L-4.6 3.6L-7 3.6Z", place), tint(0xc0503c, seen), window);
        paint(trace("M17.5-2.2L22-2.2L22 2.2L17.5 2.2Z", place), tint(0xa9743f, seen), window);
        paint(trace("M-16-4.8L3-4.8L3-3.9L-16-3.9Z", place), tint(0xffffff, 0.7 * seen), window);
    }

    /// A ship of the people who look after the sea, with its name on the hull.
    fn paint_ship(&self, v: &Visitor, window: &mut Window, cx: &mut App) {
        let Some((x, y)) = self.sails_at(v) else { return };
        let green = v.kind == Kind::Greenpeace;
        let k = ((self.horizon - self.opening.top) / 95.).min(1.15);
        let place = |px: f32, py: f32| at(x + v.dir * k * px, y + k * py);
        let (hull, name) = if green { (0x2f8f4e, "GREENPEACE") } else { (0x27323c, "SEA SHEPHERD") };
        paint(trace("M-2-33L0-33L0-58L-2-58ZM22-24L23.5-24L23.5-42L22-42Z", place), rgb(GULL), window);
        paint(trace("M-46-12L-46-24L-36-24L-36-35L6-35L11-24L26-24L26-12Z", place), rgb(0xf7faf9), window);
        paint(trace("M-30-32L-23-32L-23-27L-30-27ZM-19-32L-12-32L-12-27L-19-27ZM-8-32L-1-32L-1-27L-8-27Z", place), rgb(BEAST), window);
        paint(trace("M-24-35L-24-43L-15-43L-15-35Z", place), rgb(hull), window);
        paint(trace("M-60-13L48-13L66-18Q60-4 52 5L-53 5Q-60 0-60-13Z", place), rgb(hull), window);
        if green {
            // The rainbow on the bow.
            for (i, color) in [0xe2574c, 0xf2a33a, 0xf6dc4d, 0x4fb3d9, 0x8a63b8].into_iter().enumerate() {
                let i = i as f32 * 2.6;
                let stripe = |px: f32, py: f32| place(px - i, py);
                paint(trace("M57-15.4L59.6-16.1Q55-4 47 5L44.4 5Q52-4 57-15.4Z", stripe), rgb(color), window);
            }
        } else {
            paint(trace("M-58-4L56-4L55-2.4L-57.6-2.4Z", |px, py| place(px, py + 5.)), rgb(0x8fb4c4), window);
        }
        let font_size = 9.5 * k;
        if font_size >= 5. {
            let font = Font { weight: FontWeight::BOLD, ..font("Helvetica Neue") };
            let run = TextRun { len: name.len(), font, color: gpui::white(), background_color: None, underline: None, strikethrough: None };
            let line = window.text_system().shape_line(name.into(), px(font_size), &[run], None);
            let middle = place(-10., -5.5);
            let origin = point(middle.x - line.width() / 2., middle.y - px(font_size * 0.62));
            line.paint(origin, px(font_size * 1.24), TextAlign::Left, None, window, cx).ok();
        }
    }

    /// Where a boat is on its way across the opening.
    fn sails_at(&self, v: &Visitor) -> Option<(f32, f32)> {
        let u = (self.t - v.start) / v.lasts;
        let along = if v.dir > 0. { u } else { 1. - u };
        let x = self.opening.left - 80. + (self.opening.right - self.opening.left + 160.) * along;
        (0. ..=1.).contains(&u).then(|| (x, self.surface(self.row_at(v.depth)) + (self.t * 0.9).sin() * 0.6))
    }

    fn paint_whale(&self, v: &Visitor, window: &mut Window) {
        let u = (self.t - v.start) / v.lasts;
        if !(0. ..=1.).contains(&u) {
            return;
        }
        // First the back with its spout, then the tail as it dives.
        const DIVE: f32 = 0.62;
        let (x, y) = (self.across(v) + v.dir * u * 60., self.surface(self.row_at(v.depth)) + 2.);
        if u < DIVE {
            let low = 30. * (1. - (u / DIVE * TAU / 2.).sin());
            let place = |px: f32, py: f32| at(x + v.dir * px, y + low + py);
            paint(trace(WHALE_BACK, place), rgb(BEAST), window);
            let b = (u - 0.16) / 0.26;
            if (0. ..1.).contains(&b) {
                let mut spout = filled();
                for i in 0..22 {
                    let i = i as f32;
                    let q = (b * 1.8 + noise(i)).fract();
                    let c = place(36. + (noise(i + 7.) - 0.5) * 30. * q * q, -15. - 44. * q + 16. * q * q);
                    ellipse(&mut spout, c.x.into(), c.y.into(), 1. + 2.4 * q, 1. + 2.4 * q);
                }
                paint(spout, tint(0xffffff, 0.75 * (1. - b)), window);
            }
        } else {
            let low = 52. * (1. - ((u - DIVE) / (1. - DIVE) * TAU / 2.).sin());
            paint(trace(WHALE_TAIL, |px, py| at(x + v.dir * (px - 30.), y + low + py)), rgb(BEAST), window);
        }
    }

    fn paint_boat(&self, v: &Visitor, window: &mut Window) {
        let Some((x, y)) = self.sails_at(v) else { return };
        // Small enough to stay under the header in a low window.
        let k = ((self.horizon - self.opening.top) / 60.).min(1.);
        let (sin, cos) = ((self.t * 0.7).sin() * 0.025).sin_cos();
        let place = |px: f32, py: f32| at(x + v.dir * k * (px * cos - py * sin), y + k * (px * sin + py * cos));
        paint(trace(SAILS, place), rgb(0xffffff), window);
        paint(trace(HULL, place), rgb(BEAST), window);
    }

    fn paint_gulls(&self, v: &Visitor, window: &mut Window) {
        let u = (self.t - v.start) / v.lasts;
        if !(0. ..=1.).contains(&u) {
            return;
        }
        let along = if v.dir > 0. { u } else { 1. - u };
        let lead = self.opening.left - 80. + (self.opening.right - self.opening.left + 160.) * along;
        let sky = self.horizon - self.opening.top;
        let mut wings = PathBuilder::stroke(px(1.9));
        for i in 0..4 {
            let i = i as f32;
            let x = lead - v.dir * i * 30.;
            let y = self.horizon - sky * (0.46 + 0.26 * noise(i)) + (self.t * 0.8 + i).sin() * 4.;
            let s = 7. + 4. * noise(i + 3.);
            let flap = (self.t * (4. + noise(i)) + i).sin() * 0.5 + 0.2;
            wings.move_to(at(x - s, y - s * flap));
            wings.curve_to(at(x, y), at(x - s * 0.4, y - s * 0.55));
            wings.curve_to(at(x + s, y - s * flap), at(x + s * 0.4, y - s * 0.55));
        }
        paint(wings, rgb(GULL), window);
    }
}

/// 0 at the horizon, 1 for the row at the bottom of the window.
fn nearness(row: usize) -> f32 {
    row as f32 / (ROWS - 1) as f32
}

/// A fixed "random" number 0..1 for `i`.
fn noise(i: f32) -> f32 {
    ((i * 127.1).sin() * 43758.547).rem_euclid(1.)
}

fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn tint(c: u32, alpha: f32) -> Hsla {
    Hsla::from(rgb(c)).opacity(alpha.clamp(0., 1.))
}

/// Color of the water by nearness.
fn water_color(p: f32) -> Rgba {
    mix(WATER[0], WATER[1], p.powf(0.55))
}

fn mix(a: u32, b: u32, t: f32) -> Rgba {
    let (a, b) = (rgb(a), rgb(b));
    let m = |a: f32, b: f32| a + (b - a) * t;
    Rgba { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: 1. }
}

fn paint(path: PathBuilder, color: impl Into<Background>, window: &mut Window) {
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// A filled shape whose parts may overlap (GPUI's default would leave holes there).
fn filled() -> PathBuilder {
    PathBuilder::fill().with_style(PathStyle::Fill(FillOptions { fill_rule: FillRule::NonZero }))
}

/// Continues a path through `points` with a curve; the path is at (or goes straight to) the first.
fn smooth(path: &mut PathBuilder, points: impl Iterator<Item = (f32, f32)>) {
    let points: Vec<_> = points.collect();
    let [first, .., last] = points[..] else { return };
    path.line_to(at(first.0, first.1));
    for w in points[1..].windows(2) {
        path.curve_to(at((w[0].0 + w[1].0) / 2., (w[0].1 + w[1].1) / 2.), at(w[0].0, w[0].1));
    }
    path.line_to(at(last.0, last.1));
}

fn ellipse(path: &mut PathBuilder, x: f32, y: f32, rx: f32, ry: f32) {
    let (kx, ky) = (rx * 0.5523, ry * 0.5523);
    path.move_to(at(x + rx, y));
    path.cubic_bezier_to(at(x, y + ry), at(x + rx, y + ky), at(x + kx, y + ry));
    path.cubic_bezier_to(at(x - rx, y), at(x - kx, y + ry), at(x - rx, y + ky));
    path.cubic_bezier_to(at(x, y - ry), at(x - rx, y - ky), at(x - kx, y - ry));
    path.cubic_bezier_to(at(x + rx, y), at(x + kx, y - ry), at(x + rx, y - ky));
    path.close();
}

/// Drops and a ring where something leaves or enters the water; `a` runs from 0 to 1.
fn splash(x: f32, y: f32, a: f32, s: f32, window: &mut Window) {
    if !(0. ..1.).contains(&a) {
        return;
    }
    let mut drops = filled();
    for i in 0..13 {
        let i = i as f32;
        let (side, up) = ((noise(i) - 0.5) * 54. * s, (26. + noise(i + 40.) * 34.) * s);
        let r = (1. + noise(i + 9.) * 1.6) * s;
        ellipse(&mut drops, x + side * a, y - up * a * 2. + up * 2.3 * a * a, r, r);
    }
    paint(drops, tint(0xffffff, 0.85 * (1. - a)), window);
    let mut ring = PathBuilder::stroke(px(1.2));
    ellipse(&mut ring, x, y, (8. + 34. * a) * s, (2. + 5. * a) * s);
    paint(ring, tint(0xffffff, 0.5 * (1. - a)), window);
}

/// Draws one of the shapes above, with every point put in place by `place`.
fn trace(shape: &str, place: impl Fn(f32, f32) -> Point<Pixels>) -> PathBuilder {
    let mut path = filled();
    trace_into(&mut path, shape, place);
    path
}

fn trace_into(path: &mut PathBuilder, shape: &str, place: impl Fn(f32, f32) -> Point<Pixels>) {
    let mut rest = shape;
    while let Some(command) = rest.chars().next() {
        let args = &rest[1..];
        let end = args.find(|c: char| c.is_ascii_uppercase()).unwrap_or(args.len());
        let n = numbers(&args[..end]);
        rest = &args[end..];
        match (command, &n[..]) {
            ('M', [x, y]) => path.move_to(place(*x, *y)),
            ('L', [x, y]) => path.line_to(place(*x, *y)),
            ('Q', [a, b, x, y]) => path.curve_to(place(*x, *y), place(*a, *b)),
            ('C', [a, b, c, d, x, y]) => path.cubic_bezier_to(place(*x, *y), place(*a, *b), place(*c, *d)),
            ('Z', []) => path.close(),
            _ => debug_assert!(false, "bad shape: {command}{n:?}"),
        }
    }
}

/// `12-15 4` → [12, -15, 4].
fn numbers(s: &str) -> Vec<f32> {
    s.replace('-', " -").split_whitespace().filter_map(|n| n.parse().ok()).collect()
}

/// The system's "Reduce motion" setting.
pub fn reduce_motion(cx: &App) -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2::{class, msg_send, runtime::AnyObject};
        // SAFETY: a shared object and a getter without arguments, on the main thread.
        let on: bool = unsafe {
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            msg_send![workspace, accessibilityDisplayShouldReduceMotion]
        };
        if on {
            return true;
        }
    }
    cx.reduce_motion()
}

#[cfg(test)]
mod tests {
    // Not `super::*`: GPUI's own `test` macro would come along.
    use super::{DOLPHIN, DOLPHIN_BELLY, DOLPHIN_FIN, FISH_BELLY, HUMPBACK, HUMPBACK_BELLY, HUMPBACK_FLIPPER, HUMPBACK_GROOVES, ORCA, ORCA_BELLY, ORCA_FIN, ORCA_PATCH, ORCA_SADDLE, FISH_WING, FLYING_FISH, HULL, MAX_FISH, Opening, SAILS, SHELL, Scene, Sea, Shore, sun_at, WHALE_BACK, WHALE_TAIL, at, trace, view_height};
    use gpui::{Bounds, px, size};

    #[test]
    fn the_view_never_squeezes_the_conversation() {
        assert_eq!(view_height(834.), 252.); // the default window
        assert_eq!(view_height(394.), 64.); // the smallest window
        for room in 394..1400 {
            let view = view_height(room as f32);
            assert!((64. ..=252.).contains(&view) && room as f32 - view >= 330., "{room}: {view}");
        }
    }

    #[test]
    fn shapes_are_well_formed() {
        for shape in [DOLPHIN, DOLPHIN_BELLY, DOLPHIN_FIN, WHALE_BACK, WHALE_TAIL, SAILS, HULL, FLYING_FISH, FISH_BELLY, FISH_WING, SHELL, ORCA, ORCA_BELLY, ORCA_FIN, ORCA_PATCH, ORCA_SADDLE, HUMPBACK, HUMPBACK_BELLY, HUMPBACK_FLIPPER, HUMPBACK_GROOVES] {
            // `trace` asserts the number of coordinates per command.
            assert!(trace(shape, at).build().is_ok());
            assert!(shape.starts_with('M') && shape.ends_with('Z'));
        }
    }

    #[test]
    fn visitors_come_and_go() {
        let mut sea = Sea::calm();
        sea.beach = true;
        sea.opening = Opening { left: 330., right: 1440., top: 86., bottom: 338. };
        let (mut seen, mut bottles, mut turtles) = (0, 0, 0);
        while sea.time < 3600. {
            let before = (sea.visits, sea.bottle.is_some(), sea.turtle.is_some());
            sea.advance(0.1);
            seen += sea.visits - before.0;
            bottles += u32::from(sea.bottle.is_some() && !before.1);
            turtles += u32::from(sea.turtle.is_some() && !before.2);
            assert!(sea.visitors.len() <= 12, "{:?}", sea.visitors);
        }
        // An hour: one visit every 25 to 70 seconds, a bottle now and then, and a few turtles.
        assert!((51..=145).contains(&seen), "{seen}");
        assert!((5..=12).contains(&bottles), "{bottles}");
        assert!((12..=38).contains(&turtles), "{turtles}");
    }

    #[test]
    fn the_sun_follows_the_clock() {
        assert_eq!(sun_at(7.9), None);
        let (x, up) = sun_at(8.).unwrap();
        assert!(x < 0.1 && up == 0.);
        for hour in [17.5, 20., 23.9] {
            let (x, up) = sun_at(hour).unwrap();
            assert!((x - 0.76).abs() < 0.001 && (up - 0.6).abs() < 0.01, "{hour}: {x} {up}");
        }
        for tenth in 80..175 {
            let (a, b) = (sun_at(tenth as f32 / 10.).unwrap(), sun_at((tenth + 1) as f32 / 10.).unwrap());
            assert!(b.0 > a.0 && (0. ..=0.8).contains(&b.1));
        }
    }

    #[test]
    fn a_click_on_the_water_makes_a_fish_jump() {
        let mut sea = Sea::calm();
        sea.opening = Opening { left: 330., right: 1440., top: 86., bottom: 338. };
        assert!(!sea.leap(700., 120.), "the sky");
        for _ in 0..MAX_FISH {
            assert!(sea.leap(700., 300.));
        }
        assert!(!sea.leap(700., 300.), "enough fish");
        (0..40).for_each(|_| sea.advance(0.1));
        assert!(sea.visitors.is_empty());
    }

    #[test]
    fn the_beach_lies_around_the_composer() {
        let opening = Opening { left: 330., right: 1440., top: 86., bottom: 338. };
        let scene = Scene::new(Bounds::new(at(0., 0.), size(px(1440.), px(900.))), opening, Some(Shore::default()), 0.);
        let (line, (composer, gap)) = (scene.waterline().unwrap(), scene.shore.unwrap());
        assert!(line > composer - gap && line < composer && composer < 900.);
        assert!(scene.row_y(scene.open_rows() - 1) < line - 100.);
    }

    #[test]
    fn what_swims_is_covered_by_nearer_water() {
        let opening = Opening { left: 330., right: 1440., top: 86., bottom: 338. };
        let scene = Scene::new(Bounds::new(at(0., 0.), size(px(1440.), px(920.))), opening, None, 0.);
        assert!(scene.horizon > opening.top && scene.horizon < opening.bottom);
        for depth in [0.02, 0.6, 0.72] {
            let row = scene.row_at(depth);
            let wanted = scene.horizon + (opening.bottom - scene.horizon) * depth;
            assert!((scene.surface(row) - wanted).abs() < 16., "{depth}: {} for {wanted}", scene.surface(row));
            // The next row of water starts at the water line.
            assert_eq!(scene.surface(row), scene.row_y(row + 1));
            assert!(row + 1 < scene.open_rows());
        }
    }
}
