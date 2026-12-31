//! Short transitions. A value moves only after it changed, and frames are asked for only while one
//! moves: at rest and during playback this costs nothing.
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    time::{Duration, Instant},
};

const SHORT: Duration = Duration::from_millis(130);
const LONG: Duration = Duration::from_millis(190);
/// The splash: the logo comes, stays for a moment, and the start screen comes up around it.
const LOGO: f32 = 0.28;
const HOLD: f32 = 0.5;
const REVEAL: f32 = 0.4;

struct Item {
    from: f32,
    to: f32,
    start: Instant,
    seen: bool,
}
impl Item {
    fn at(&self, now: Instant, length: Duration) -> f32 {
        let t = now.duration_since(self.start).as_secs_f32() / length.as_secs_f32();
        self.from + (self.to - self.from) * ease(t)
    }
}

/// Fast at first, then it settles.
fn ease(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}

pub struct Motion {
    on: bool,
    now: Instant,
    items: RefCell<HashMap<String, Item>>,
    glows: RefCell<HashMap<String, Item>>,
    moving: Cell<bool>,
    splash: Option<Instant>,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            on: false,
            now: Instant::now(),
            items: Default::default(),
            glows: Default::default(),
            moving: Cell::new(false),
            splash: None,
        }
    }
}
impl Motion {
    pub fn begin(&mut self, on: bool, now: Instant) {
        self.on = on;
        self.now = now;
        self.moving.set(false);
        for map in [&mut self.items, &mut self.glows] {
            map.get_mut().values_mut().for_each(|i| i.seen = false)
        }
    }
    /// Forgets what is no longer on the screen. True while another frame is needed.
    pub fn end(&mut self) -> bool {
        for map in [&mut self.items, &mut self.glows] {
            map.get_mut().retain(|_, i| i.seen)
        }
        self.moving.get()
    }
    fn step(&self, item: &mut Item, to: f32, length: Duration) -> f32 {
        item.seen = true;
        if !self.on {
            item.from = to;
            item.to = to;
            return to;
        }
        if item.to != to {
            item.from = item.at(self.now, length);
            item.to = to;
            item.start = self.now;
        }
        if item.from == item.to {
            return to;
        }
        if self.now.duration_since(item.start) >= length {
            item.from = to;
            return to;
        }
        self.moving.set(true);
        item.at(self.now, length)
    }
    fn value(&self, key: &str, first: f32, to: f32) -> f32 {
        let mut items = self.items.borrow_mut();
        if let Some(item) = items.get_mut(key) {
            return self.step(item, to, LONG);
        }
        let mut item = Item {
            from: first,
            to: first,
            start: self.now,
            seen: true,
        };
        let v = self.step(&mut item, to, LONG);
        items.insert(key.to_owned(), item);
        v
    }
    /// From 0 to 1 and back, as something goes on and off. What is on when it first shows, is on.
    pub fn switch(&self, key: &str, on: bool) -> f32 {
        let to = f32::from(on);
        self.value(key, to, to)
    }
    /// From 0 to 1, each time that something comes up.
    pub fn enter(&self, key: &str) -> f32 {
        self.value(key, 0., 1.)
    }
    /// How much a control is lit by the pointer.
    pub fn glow(&self, id: &str, hot: bool) -> f32 {
        let mut glows = self.glows.borrow_mut();
        if !hot && !glows.contains_key(id) {
            return 0.;
        }
        let item = glows.entry(id.to_owned()).or_insert(Item {
            from: 0.,
            to: 0.,
            start: self.now,
            seen: true,
        });
        let v = self.step(item, f32::from(hot), SHORT);
        if v == 0. && !hot {
            item.seen = false
        }
        v
    }
    pub fn start_splash(&mut self, now: Instant) {
        self.splash = Some(now)
    }
    /// How far the logo and then the screen behind it have come, until both are there.
    pub fn splash(&self) -> Option<(f32, f32)> {
        let t = self.now.duration_since(self.splash?).as_secs_f32();
        if !self.on || t >= HOLD + REVEAL {
            return None;
        }
        self.moving.set(true);
        Some((ease(t / LOGO), ease((t - HOLD) / REVEAL)))
    }
}

/// Between two colours with alpha.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    (0..4).fold(0, |out, i| {
        let part = |c: u32| (c >> (i * 8) & 255) as f32;
        out | ((part(a) + (part(b) - part(a)) * t).round() as u32) << (i * 8)
    })
}

/// Whether Windows is set to show animations.
pub fn wanted() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let mut on = 1i32;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    on != 0
}

#[test]
fn frames_are_only_asked_for_while_something_moves() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut m = Motion::default();
    let mut frame = |ms, on, hot| {
        m.begin(true, at(ms));
        let v = (m.switch("panel", on), m.glow("play", hot));
        (v.0, v.1, m.end())
    };
    assert_eq!(frame(0, false, false), (0., 0., false));
    assert_eq!(frame(10, true, true), (0., 0., true));
    let (panel, glow, moving) = frame(80, true, true);
    assert!(panel > 0. && panel < 1. && glow > 0. && glow < 1. && moving);
    assert_eq!(frame(400, true, true), (1., 1., false));
    // It turns round where it is.
    frame(410, false, true);
    let (half, ..) = frame(450, false, true);
    let (back, ..) = frame(450, true, true);
    assert_eq!(half, back);
}
#[test]
fn without_animations_everything_is_there_at_once() {
    let mut m = Motion::default();
    m.start_splash(Instant::now());
    m.begin(false, Instant::now());
    assert_eq!(
        (m.enter("a"), m.glow("b", true), m.splash()),
        (1., 1., None)
    );
    assert!(!m.end());
    assert_eq!(mix(0x00000000, 0xffffff80, 0.5), 0x80808040);
}
