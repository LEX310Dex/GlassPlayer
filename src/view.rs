use super::*;
use base64::{Engine, prelude::BASE64_STANDARD};
pub type Rect = [f32; 4];
pub fn inside([x, y, w, h]: Rect, p: [f32; 2]) -> bool {
    p[0] >= x && p[1] >= y && p[0] < x + w && p[1] < y + h
}
#[derive(Clone, Default)]
pub struct Hit {
    pub rect: Rect,
    pub id: String,
    pub tip: String,
}
pub struct Popup {
    pub choices: Vec<(String, String)>,
    pub selected: String,
    pub rect: Rect,
    pub offset: usize,
    pub scroll_rows: f32,
    pub lines_per_notch: f32,
    pub cursor: Option<usize>,
}
impl Popup {
    pub fn rows(&self) -> usize {
        ((self.rect[3] - 12.) / 32.) as usize
    }
    pub fn scroll_by(&mut self, rows: f32) {
        let end = self.choices.len().saturating_sub(self.rows());
        self.scroll_rows = (self.scroll_rows + rows).clamp(0., end as f32);
        self.offset = self.scroll_rows.round() as usize;
        self.cursor = None;
    }
    pub fn navigate(&mut self, step: isize) {
        let start = self.cursor.or_else(|| {
            self.choices
                .iter()
                .position(|(id, _)| *id == self.selected)
                .filter(|&i| i >= self.offset && i < self.offset + self.rows())
        });
        let i = start
            .map_or(self.offset, |i| i.saturating_add_signed(step))
            .min(self.choices.len() - 1);
        self.offset = self.offset.clamp((i + 1).saturating_sub(self.rows()), i);
        self.scroll_rows = self.offset as f32;
        self.cursor = Some(i);
    }
}
#[test]
fn popup_keeps_fractional_wheel_motion_and_keyboard_selection() {
    let mut p = Popup {
        choices: (0..30).map(|i| (i.to_string(), String::new())).collect(),
        selected: "12".into(),
        rect: [0., 0., 265., 428.],
        offset: 6,
        scroll_rows: 6.,
        lines_per_notch: 3.,
        cursor: None,
    };
    for _ in 0..20 {
        p.scroll_by(0.05);
    }
    assert_eq!(p.offset, 7);
    p.navigate(1);
    assert_eq!(p.cursor, Some(13));
    p.navigate(13);
    assert_eq!((p.cursor, p.offset), (Some(26), 14));
    p.scroll_by(99.);
    assert_eq!((p.cursor, p.offset), (None, 17));
    p.scroll_by(-1.);
    assert_eq!(p.offset, 16);
    p.scroll_by(-99.);
    assert_eq!(p.offset, 0);
}
#[derive(Default)]
pub struct Ui {
    pub glass_state: u8,
    pub last_move: Option<Instant>,
    pub top_since: Option<Instant>,
    pub w: f32,
    pub h: f32,
    pub dpi: f32,
    pub full: bool,
    pub borderless: bool,
    pub mini: Option<mini::Mini>,
    pub motion: motion::Motion,
    /// Whether Windows shows animations.
    pub animated: bool,
    /// The panel that is open, or the last one while it goes away.
    pub shown: String,
    pub mini_last: Option<windows_sys::Win32::Foundation::RECT>,
    /// Asked for in fullscreen, which has to end first.
    pub mini_next: bool,
    pub max: bool,
    pub top: bool,
    pub pin: bool,
    pub wake: Option<Instant>,
    pub panel: String,
    pub info: bool,
    pub more: bool,
    pub folded: bool,
    pub side: Rect,
    pub card: Rect,
    pub scroll: f32,
    pub info_scroll: f32,
    pub limit: f32,
    pub info_limit: f32,
    pub section: usize,
    pub reveal: bool,
    pub hover: String,
    pub point: [f32; 2],
    pub hits: Vec<Hit>,
    pub drag: Option<Hit>,
    pub seek: Option<f64>,
    pub confirm: Option<(String, Vec<&'static str>)>,
    pub popup: Option<Popup>,
    pub context: String,
    pub binding: String,
    pub edit: String,
    pub input: String,
    pub note: Option<(String, Instant)>,
    pub sprites: HashMap<String, Pic>,
    pub tip_since: Option<Instant>,
    pub tip_show: bool,
}
impl Ui {
    pub fn visible(&self) -> bool {
        (!self.full && !self.borderless)
            || self.wake.is_some()
            || !self.panel.is_empty()
            || self.drag.is_some()
            || self.popup.is_some()
    }
    pub fn hit(&self, pt: [f32; 2]) -> Hit {
        self.hits
            .iter()
            .rev()
            .find(|h| inside(h.rect, pt))
            .cloned()
            .unwrap_or_default()
    }
}
fn image(w: u32, h: u32, b: Vec<u8>) -> Option<Pic> {
    let frame = ImageFrame::from_bgra(w, h, b, Duration::ZERO).ok()?;
    Some(Arc::new(RenderImage::from_frames([frame])))
}
pub fn preview_image(v: &Value) -> Option<Pic> {
    let mut b = BASE64_STANDARD.decode(v["pixels"].as_str()?).ok()?;
    for p in b.as_chunks_mut::<4>().0 {
        p[3] = 255
    }
    image(num(v, "w") as u32, num(v, "h") as u32, b)
}
fn sprites() -> HashMap<String, Pic> {
    let data = miniz_oxide::inflate::decompress_to_vec_zlib(include_bytes!("../assets/sprites.z"))
        .unwrap();
    let mut bytes = data.as_slice();
    let mut out = HashMap::new();
    while let Some(n) = bytes.iter().position(|&b| b == 0) {
        let id = std::str::from_utf8(&bytes[..n]).unwrap();
        bytes = &bytes[n + 1..];
        let dim = |i| u16::from_le_bytes([bytes[i], bytes[i + 1]]) as u32;
        let (w, h) = (dim(0), dim(2));
        let end = 4 + (w * h * 4) as usize;
        out.insert(id.to_string(), image(w, h, bytes[4..end].to_vec()).unwrap());
        bytes = &bytes[end..];
    }
    out
}
fn texture(sample: &str, p: &Value) -> Option<Pic> {
    let data = BASE64_STANDARD.decode(sample).ok()?;
    if data.len() != 3840 {
        return None;
    }
    let mut out = Vec::with_capacity(5120);
    let scale = 1. + num(p, "refraction") as f32 * 0.0018;
    let radius = (num(p, "frost") / 30.).round() as i32;
    let sat = 0.5 + num(p, "saturation") as f32 * 0.013;
    for y in 0..40 {
        for x in 0..32 {
            let sx = ((x as f32 - 15.5) / scale + 15.5).round() as i32;
            let sy = ((y as f32 - 19.5) / scale + 19.5).round() as i32;
            let mut c = [0f32; 3];
            let mut total = 0.;
            for j in (sy - radius).max(0)..=(sy + radius).min(39) {
                for i in (sx - radius).max(0)..=(sx + radius).min(31) {
                    let base = (j * 32 + i) as usize * 3;
                    for z in 0..3 {
                        c[z] += data[base + z] as f32
                    }
                    total += 1.;
                }
            }
            let gray = (c[0] * 0.21 + c[1] * 0.72 + c[2] * 0.07) / total;
            for ch in c.iter().rev() {
                out.push((gray + (ch / total - gray) * sat) as u8)
            }
            out.push(255)
        }
    }
    image(32, 40, out)
}
/// A generous estimate: Latin letters take a little over half the width of CJK ones.
pub fn text_width(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|c| if (c as u32) < 0x2e80 { 0.58 } else { 1. })
        .sum::<f32>()
        * size
}
pub fn alpha(color: u32, a: u32) -> u32 {
    color << 8 | a.min(255)
}
pub fn div_at([x, y, w, h]: Rect) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w.max(0.)))
        .h(px(h.max(0.)))
}
pub struct Paint<'a> {
    pub root: Div,
    pub hits: Vec<Hit>,
    pub clip: Rect,
    pub hot: &'a str,
    pub motion: &'a motion::Motion,
    /// Where the logo of the start screen is.
    pub logo: Option<Rect>,
    pub sprites: &'a HashMap<String, Pic>,
    pub dark: bool,
    pub fg: u32,
    pub soft: u32,
    pub accent: u32,
    pub base: u32,
    pub rail: u32,
    pub hover: u32,
    pub active: u32,
    pub fs: f32,
    dpi: f32,
}
pub const MINT: u32 = 0x65e6ae;
impl<'a> Paint<'a> {
    fn new(a: &'a Player) -> Self {
        let s = &a.ui;
        let dark = a.lib.prefs["dark"] == true;
        Self {
            root: div().relative().size_full(),
            hits: vec![],
            clip: [0., 0., s.w, s.h],
            hot: &s.hover,
            motion: &s.motion,
            logo: None,
            sprites: &s.sprites,
            dark,
            fg: if dark { 0xf3f5f4 } else { 0x181f1e },
            soft: if dark { 0xbcc9c4 } else { 0x45554f },
            accent: if dark { MINT } else { 0x00895f },
            base: if dark { 0x171919 } else { 0xf5faf8 },
            rail: if dark { 0xffffff30 } else { 0x253e332e },
            hover: if dark { 0xffffff16 } else { 0x071e1713 },
            active: if dark { 0x38e8a421 } else { 0x00996722 },
            dpi: s.dpi,
            fs: (num(&a.lib.prefs, "size") as f32).clamp(12., 20.),
        }
    }
    pub fn add(&mut self, element: impl IntoElement) {
        self.root = std::mem::replace(&mut self.root, div()).child(element)
    }
    pub fn region(&mut self, r: Rect, f: impl FnOnce(&mut Self)) {
        let old = self.clip;
        let outer = std::mem::replace(
            &mut self.root,
            div_at([r[0] - old[0], r[1] - old[1], r[2], r[3]]).overflow_hidden(),
        );
        self.clip = r;
        f(self);
        self.clip = old;
        let inner = std::mem::replace(&mut self.root, outer);
        self.add(inner)
    }
    /// Draws something that is partly there, a little beside its place. The pointer finds it where
    /// it will be, and only while it is `live`.
    pub fn fade<R>(
        &mut self,
        t: f32,
        [dx, dy]: [f32; 2],
        live: bool,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let hits = self.hits.len();
        let result = if t < 1. {
            let layer = div()
                .absolute()
                .size_full()
                .left(px(dx * (1. - t)))
                .top(px(dy * (1. - t)))
                .opacity(t);
            let outer = std::mem::replace(&mut self.root, layer);
            let result = f(self);
            let inner = std::mem::replace(&mut self.root, outer);
            self.add(inner);
            result
        } else {
            f(self)
        };
        if !live {
            self.hits.truncate(hits)
        }
        result
    }
    pub fn glow(&self, id: &str) -> f32 {
        self.motion.glow(id, self.hot == id)
    }
    /// Play and pause, one turning into the other.
    fn play_icon(&mut self, r: Rect, playing: bool) {
        let t = self.motion.switch("playing", playing);
        for (t, id) in [(1. - t, "playd"), (t, "paused")] {
            if t > 0. {
                let sprites = self.sprites;
                self.fade(t, [0., 0.], true, |b| b.pic(r, &sprites[id], 0., false))
            }
        }
    }
    fn local(&self, [x, y, w, h]: Rect) -> Rect {
        [x - self.clip[0], y - self.clip[1], w, h]
    }
    pub fn zone(&mut self, r: Rect, id: &str, tip: &str) {
        let [x, y, w, h] = r;
        let [l, t, c, d] = self.clip;
        let a = x.max(l);
        let b = y.max(t);
        let width = (x + w).min(l + c) - a;
        let height = (y + h).min(t + d) - b;
        if width <= 0. || height <= 0. {
            return;
        }
        let rect = [a, b, width, height];
        self.hits.push(Hit {
            rect,
            id: id.into(),
            tip: tip.into(),
        });
        if id.starts_with("resize:") {
            use gpui::CursorStyle::*;
            let cursor = match id.rsplit(':').next().unwrap() {
                "x" => ResizeLeftRight,
                "y" => ResizeUpDown,
                "r" => ResizeUpLeftDownRight,
                _ => ResizeUpRightDownLeft,
            };
            self.add(div_at(self.local(rect)).cursor(cursor))
        } else if !matches!(id, "" | "block" | "video" | "move" | "cancel") {
            self.add(div_at(self.local(rect)).cursor_pointer())
        }
    }
    pub fn bg(&mut self, r: Rect, color: u32, radius: f32) {
        self.add(div_at(self.local(r)).bg(rgba(color)).rounded(px(radius)))
    }
    pub fn pic(&mut self, r: Rect, pic: &Pic, radius: f32, cover: bool) {
        self.add(
            div_at(self.local(r)).child(
                img(pic.clone())
                    .absolute()
                    .size_full()
                    .object_fit(if cover {
                        ObjectFit::Cover
                    } else {
                        ObjectFit::Fill
                    })
                    .rounded(px(radius)),
            ),
        )
    }
    pub fn icon(&mut self, r: Rect, id: &str, on: bool) {
        let suffix = if matches!(id, "brand" | "waves") {
            ""
        } else {
            match (self.dark, on) {
                (true, false) => "",
                (true, true) => "g",
                (false, false) => "d",
                _ => "l",
            }
        };
        if let Some(p) = self.sprites.get(&format!("{id}{suffix}")) {
            self.pic(r, p, 0., false)
        }
    }
    pub fn text(
        &mut self,
        r: Rect,
        s: impl Into<String>,
        size: f32,
        c: u32,
        align: i32,
        bold: bool,
    ) {
        if r[2] <= 0. {
            return;
        }
        let snap = |v: f32| (v * self.dpi).round() / self.dpi;
        let size = snap(size);
        let mut rect = self.local(r);
        rect[0] = snap(r[0]) - self.clip[0];
        rect[1] = snap(r[1]) - self.clip[1];
        let mut d = div_at(rect)
            .flex()
            .items_center()
            .overflow_hidden()
            .text_size(px(size))
            .line_height(px(snap(size + 5.)))
            .text_color(rgb(c))
            .whitespace_nowrap();
        if align == 0 {
            d = d.justify_center()
        } else if align > 0 {
            d = d.justify_end()
        }
        if bold {
            d = d.font_weight(gpui::FontWeight::SEMIBOLD)
        }
        self.add(d.child(div().min_w(px(0.)).text_ellipsis().child(s.into())))
    }
    pub fn btn(&mut self, r: Rect, id: &str, t: impl Into<String>, on: bool) {
        let rest = motion::mix(self.hover, self.rail, self.glow(id));
        let chosen = self.motion.switch(id, on);
        self.bg(r, motion::mix(rest, self.active, chosen), 7.);
        self.text(
            [r[0] + 3., r[1], r[2] - 6., r[3]],
            t,
            self.fs - 1.,
            if on { self.accent } else { self.fg },
            0,
            on,
        );
        self.zone(r, id, "")
    }
    pub fn tool(&mut self, [x, y, w, h]: Rect, id: &str, icon: &str, on: bool, tip: &str) {
        let r = [x, y, w, h];
        let glow = self.glow(id);
        let chosen = self.motion.switch(id, on);
        if glow > 0. || chosen > 0. {
            let lit = if id == "quit" { 0xd93b48ff } else { self.hover };
            let color = motion::mix(lit & !255, lit, glow);
            self.bg(
                r,
                if chosen > 0. {
                    motion::mix(color, self.active, chosen)
                } else {
                    color
                },
                if w == CAPTION { 0. } else { 8. },
            )
        }
        let size = if w < 32. {
            16.
        } else if id == "prev" || id == "next" {
            23.
        } else {
            19.
        };
        let size = if w == CAPTION {
            size
        } else {
            size + glow * 1.2
        };
        self.icon(
            [x + (w - size) / 2., y + (h - size) / 2., size, size],
            icon,
            on,
        );
        self.zone(r, id, tip)
    }
    pub fn slider(&mut self, [x, y, w, h]: Rect, id: &str, value: f32) {
        let v = w * value.clamp(0., 1.);
        let cy = y + h / 2.;
        self.bg([x, cy - 1.8, w, 3.6], self.rail, 2.);
        self.bg([x, cy - 1.8, v, 3.6], alpha(self.accent, 255), 2.);
        let glow = self.glow(id);
        let radius = if id == "seek" { 6. * glow } else { 5. + glow };
        if radius > 0. {
            self.bg(
                [x + v - radius, cy - radius, radius * 2., radius * 2.],
                alpha(self.accent, 255),
                radius,
            )
        }
        self.zone([x, y, w, h], id, "")
    }
}
impl Player {
    pub fn update_images(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        for i in 0..2 {
            if let Some(old) = self.images[i].take() {
                cx.drop_image(old, Some(w))
            }
            self.images[i] = self.samples[i]
                .as_deref()
                .and_then(|s| texture(s, &self.lib.prefs))
        }
    }
    fn layout(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.ui.mini_next && !w.is_fullscreen() {
            self.ui.mini_next = false;
            self.enter_mini(true)
        }
        let n = if self.ui.info && self.media.loaded {
            self.details().0.len()
        } else {
            0
        };
        let s = &mut self.ui;
        let p = &self.lib.prefs;
        if s.shown != s.panel && !s.panel.is_empty() {
            s.shown = s.panel.clone()
        }
        if s.sprites.is_empty() {
            s.sprites = sprites();
            let weak = cx.weak_entity();
            let hwnd = self.hwnd;
            w.on_next_frame(move |_, cx| {
                rf_glass::set_opening(hwnd, false);
                rf_glass::shown(hwnd);
                look::cloak(hwnd, false);
                let _ = weak.update(cx, |a, _| {
                    a.log(json!({"event":"present","dpi":a.ui.dpi,"w":a.ui.w,"h":a.ui.h}))
                });
            });
        }
        s.w = w.viewport_size().width.into();
        s.h = w.viewport_size().height.into();
        s.dpi = w.scale_factor();
        s.max = w.is_maximized();
        let borderless = !w.is_fullscreen()
            && (p["borderless"] == true || s.mini.is_some())
            && !self.media.path.is_empty();
        if s.full != w.is_fullscreen() || s.borderless != borderless {
            s.borderless = borderless;
            s.wake = borderless.then(Instant::now);
            s.top = false;
            s.full = w.is_fullscreen();
            s.last_move = Some(Instant::now());
            // Suppress the Windows 11 one-pixel border and corners in video-only modes.
            let corner: i32 = if s.full || borderless && s.mini.is_none() {
                1
            } else {
                2
            };
            let border: u32 = if s.full || borderless {
                0xfffffffe
            } else {
                0xffffffff
            };
            unsafe {
                use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
                DwmSetWindowAttribute(self.hwnd as _, 33, (&corner as *const i32).cast(), 4);
                DwmSetWindowAttribute(self.hwnd as _, 34, (&border as *const u32).cast(), 4);
            }
        }
        let top = if p["fixedTop"] == true && !s.full && !borderless {
            48.
        } else {
            0.
        };
        let bottom = if !s.full && !borderless { 88. } else { 0. };
        let inset = top;
        let height = (s.h - inset - if s.visible() { 88. } else { 0. } - 26.).max(1.);
        let width = (s.w - 26.).max(1.);
        let fs = num(p, "size") as f32;
        let loaded = self.media.loaded;
        let size = |k: &str, d: &str, default: f32| {
            p["panelSizes"][k][d].as_f64().map_or(default, |v| v as f32)
        };
        let side = size(
            &s.shown,
            "width",
            if s.shown == "queue" || s.shown == "settings" {
                30. * fs
            } else {
                26. * fs
            },
        )
        .clamp(
            298.,
            (width * 0.76)
                .min(if s.info && loaded {
                    width - 258.
                } else {
                    width
                })
                .max(298.),
        );
        s.side = [
            s.w - 13. - side,
            inset + 13.,
            side,
            size(&s.shown, "height", height).clamp(214., height.max(214.)),
        ];
        let card = size("info", "width", 372.).clamp(
            246.,
            (width * 0.76)
                .min(if s.panel.is_empty() {
                    width
                } else {
                    width - side - 12.
                })
                .max(246.),
        );
        let auto = 136. + (fs + 12.) * (n + 2) as f32;
        let h = if s.folded {
            47.
        } else if s.more {
            size("info", "moreHeight", height)
        } else {
            size("info", "height", auto)
        };
        s.card = [13., inset + 13., card, h.min(height)];
        let dp = |a: f32| (a * s.dpi).round() as i32;
        let rect = |[x, y, w, h]: Rect| [dp(x), dp(y - top), dp(w), dp(h)];
        let region = |show: bool, r| {
            if show && loaded && p["glass"] == true {
                Some(rect(r))
            } else {
                None
            }
        };
        let regions = [region(s.info, s.card), region(!s.panel.is_empty(), s.side)];
        let playing = !self.media.path.is_empty();
        let g = (
            dp(s.w),
            dp(s.h),
            dp(top),
            dp(bottom),
            playing,
            s.max,
            regions,
        );
        if g.0 > 0 && g.1 > 0 && self.geometry != Some(g) {
            self.geometry = Some(g);
            unsafe {
                SetWindowPos(
                    self.video as _,
                    HWND_BOTTOM,
                    0,
                    g.2,
                    g.0,
                    (g.1 - g.2 - g.3).max(1),
                    SWP_NOACTIVATE
                        | if playing {
                            SWP_SHOWWINDOW
                        } else {
                            SWP_HIDEWINDOW
                        },
                );
            }
            look::frame(self.hwnd, s.max);
            self.send(json!({"op":"backdrop","value":regions,"moved":true}));
        }
    }
    fn bars(&self, b: &mut Paint) {
        let s = &self.ui;
        let p = &self.lib.prefs;
        let m = &self.media;
        let (w, h) = (s.w, s.h);
        let playing = !m.path.is_empty();
        let solid = p["glass"] != true
            || matches!(rf_glass::state(self.hwnd), rf_glass::GlassState::Failed(_));
        let shade = alpha(
            b.base,
            if solid {
                255
            } else if s.max {
                158
            } else {
                133
            },
        );
        let fixed = p["fixedTop"] == true;
        if !playing {
            b.bg([0., 0., w, h], shade, 0.);
            let t = if fixed { 60. } else { 12. };
            let width = w - 24. - (s.side[2] + 12.) * b.motion.switch("panel", !s.panel.is_empty());
            let height = h - t - 100.;
            let cx = 12. + width / 2.;
            let cy = t + height / 2.;
            let r = [12., t, width, height];
            b.bg(
                r,
                alpha(
                    if b.dark { 0x121615 } else { 0xf4fbf7 },
                    if b.dark { 212 } else { 187 },
                ),
                14.,
            );
            b.icon(r, "waves", false);
            let edge = (height * 0.25).clamp(70., 122.);
            let logo = [cx - edge / 2., cy - edge + 8., edge, edge];
            b.logo = Some(logo);
            b.icon(logo, "brand", false);
            let btn = [cx - 79., cy + 30., 158., 43.];
            b.bg(
                btn,
                motion::mix(0x64e5aeff, 0x83f2bfff, b.glow("open")),
                11.,
            );
            b.pic(
                [cx - 51., cy + 41., 21., 21.],
                &s.sprites["folderd"],
                0.,
                false,
            );
            b.text(
                [cx - 26., cy + 30., 98., 43.],
                l!("Open Video", "打开视频"),
                b.fs + 1.,
                0x08291f,
                0,
                true,
            );
            b.zone(btn, "open", l!("Open Video  Ctrl+O", "打开视频  Ctrl+O"));
            b.text(
                [cx - 130., cy + 82., 260., 28.],
                l!("or drop videos and folders here", "或拖入视频和文件夹"),
                b.fs - 1.,
                b.soft,
                0,
                false,
            );
        }
        let t = b.motion.switch("bar", s.visible());
        if t > 0. {
            b.fade(t, [0., 0.], s.visible(), |b| {
                if s.mini.is_some() {
                    self.mini_bar(b)
                } else {
                    self.bottom_bar(b, shade)
                }
            })
        }
    }
    fn bottom_bar(&self, b: &mut Paint, shade: u32) {
        let s = &self.ui;
        let p = &self.lib.prefs;
        let m = &self.media;
        let (w, h) = (s.w, s.h);
        let bar = h - 88.;
        let y = bar + 50.;
        b.bg(
            [0., bar, w, 88.],
            if s.full || s.borderless {
                alpha(b.base, 233)
            } else {
                shade
            },
            0.,
        );
        b.zone([0., bar, w, 88.], "block", "");
        let pos = s.seek.unwrap_or(m.pos);
        b.slider(
            [20., bar, w - 40., 24.],
            "seek",
            (pos / m.dur.max(0.01)) as f32,
        );
        b.tool(
            [17., y - 17., 34., 34.],
            "mute",
            if m.tick["mute"] == "yes" || num(p, "volume") == 0. {
                "mute"
            } else {
                "volume"
            },
            false,
            l!("Mute  M", "静音  M"),
        );
        let vw = if w < 880. { 52. } else { 92. };
        b.slider(
            [57., y - 14., vw, 28.],
            "sl:volume",
            num(p, "volume") as f32 / 200.,
        );
        let volume = num(p, "volume");
        let mid = 57. + vw / 2.;
        if (volume - 100.).abs() > 12. {
            b.bg([mid - 0.75, y - 4., 1.5, 8.], alpha(b.soft, 200), 0.75);
        }
        if s.hover == "sl:volume"
            || s.drag.as_ref().is_some_and(|d| d.id == "sl:volume")
            || volume > 100.
        {
            b.text(
                [57. + vw * (volume as f32 / 200.) - 27., y - 32., 54., 18.],
                format!("{volume:.0}%"),
                12.,
                if volume > 100. { b.accent } else { b.fg },
                0,
                true,
            );
        }
        let time = if w < 820. {
            clock(pos)
        } else {
            format!("{}  /  {}", clock(pos), clock(m.dur))
        };
        b.text(
            [vw + 72., y - 16., w / 2. - vw - 188., 32.],
            time,
            b.fs.min(15.) - 1.,
            b.soft,
            -1,
            true,
        );
        // A narrow window needs the room on the right for the buttons there.
        let center = w / 2. - (760. - w).max(0.) / 2.;
        let gap = if w < 810. { 37. } else { 49. };
        let mode = (num(p, "mode") as usize) % 4;
        for (i, id, icon, tip) in [
            (
                -2,
                "mode",
                ["order", "loop", "one", "shuffle"][mode],
                mode_name(mode),
            ),
            (-1, "prev", "prev", l!("Previous  PageUp", "上一个  PageUp")),
            (1, "next", "next", l!("Next  PageDown", "下一个  PageDown")),
            (2, "stop", "stop", l!("Stop  S", "停止  S")),
        ] {
            let x = center + gap * i as f32;
            b.tool(
                [x - 17., y - 17., 34., 34.],
                id,
                icon,
                id == "mode" && mode != 0,
                tip,
            )
        }
        let r = 23. + b.glow("play");
        b.bg([center - r, y - r, r * 2., r * 2.], alpha(MINT, 255), r);
        b.play_icon(
            [center - 12., y - 12., 24., 24.],
            m.loaded && !m.paused && !m.ended,
        );
        b.zone(
            [center - r, y - r, 2. * r, 2. * r],
            "play",
            l!("Play / Pause  Space", "播放 / 暂停  空格"),
        );
        let step = if w < 860. { 34. } else { 42. };
        for (i, id, icon, tip) in [
            (
                0,
                "full",
                if s.full { "exit" } else { "full" },
                l!("Fullscreen  F", "全屏  F"),
            ),
            (5, "info", "info", l!("Video Info  I", "视频信息  I")),
            (1, "pop", "newWindow", l!("Pop Out  P", "小窗播放  P")),
            (2, "queue", "list", l!("Playlist  L", "播放列表  L")),
            (3, "history", "history", l!("History  H", "播放历史  H")),
            (
                4,
                "tracks",
                "cc",
                l!("Audio & Subtitles  T", "音轨和字幕  T"),
            ),
        ] {
            b.tool(
                [w - 52. - i as f32 * step, y - 17., 34., 34.],
                id,
                icon,
                s.panel == id || id == "info" && s.info,
                tip,
            )
        }
        b.btn(
            [w - 76. - 6. * step, y - 16., 57., 32.],
            "pick:speed",
            format!("{}×", num(p, "speed")),
            false,
        );
        if (s.hover == "seek" || s.seek.is_some()) && m.dur > 0. {
            let x = s.point[0].clamp(52., w - 52.);
            let at = s
                .seek
                .unwrap_or_else(|| m.dur * ((s.point[0] - 20.) / (w - 40.)) as f64);
            let r = [x - 43., bar - 30., 86., 29.];
            b.bg(r, alpha(b.base, 242), 8.);
            b.text(r, clock(at), 13., b.fg, 0, true)
        }
    }
    /// What the pop-out shows while the pointer is over it.
    fn mini_bar(&self, b: &mut Paint) {
        let s = &self.ui;
        let m = &self.media;
        let (w, h) = (s.w, s.h);
        let shade = alpha(b.base, 205);
        b.bg([0., 0., w, 38.], shade, 0.);
        b.bg([0., h - 32., w, 32.], shade, 0.);
        b.zone([0., h - 32., w, 32.], "block", "");
        let muted = m.tick["mute"] == "yes" || num(&self.lib.prefs, "volume") == 0.;
        for (x, id, icon, tip) in [
            (
                5.,
                "pop",
                "restore",
                l!("Back to Player  Esc", "返回播放器  Esc"),
            ),
            (
                39.,
                "mute",
                if muted { "mute" } else { "volume" },
                l!("Mute  M", "静音  M"),
            ),
            (w - 37., "quit", "close", l!("Close", "关闭")),
        ] {
            b.tool([x, 3., 32., 32.], id, icon, false, tip)
        }
        b.text(
            [76., 0., w - 118., 38.],
            format!("{} / {}", clock(s.seek.unwrap_or(m.pos)), clock(m.dur)),
            12.,
            b.soft,
            1,
            true,
        );
        let (cx, cy) = (w / 2., h / 2.);
        let r = 22. + b.glow("play") * 1.5;
        b.bg([cx - r, cy - r, r * 2., r * 2.], alpha(MINT, 255), r);
        b.play_icon(
            [cx - 11., cy - 11., 22., 22.],
            m.loaded && !m.paused && !m.ended,
        );
        b.zone([cx - r, cy - r, r * 2., r * 2.], "play", "");
        b.slider(
            [20., h - 27., w - 40., 22.],
            "seek",
            (s.seek.unwrap_or(m.pos) / m.dur.max(0.01)) as f32,
        )
    }
    fn top_bar(&self, b: &mut Paint) {
        let s = &self.ui;
        let fixed = self.lib.prefs["fixedTop"] == true && !s.borderless;
        let on = s.mini.is_none() && (s.top || fixed && !s.full);
        let t = b.motion.switch("top", on);
        if t > 0. && s.mini.is_none() {
            b.fade(t, [0., -10.], on, |b| self.top_buttons(b, fixed))
        }
    }
    fn top_buttons(&self, b: &mut Paint, fixed: bool) {
        let s = &self.ui;
        let bar = [0., 0., s.w, 48.];
        b.bg(
            bar,
            alpha(
                b.base,
                if self.lib.prefs["glass"] != true {
                    255
                } else if s.full || !fixed {
                    244
                } else if s.max {
                    147
                } else {
                    105
                },
            ),
            0.,
        );
        b.zone(bar, if s.full { "block" } else { "move" }, "");
        b.icon([15., 11., 26., 26.], "brand", false);
        b.text([50., 0., 112., 48.], "GlassPlayer", 16., b.fg, -1, true);
        b.text(
            [165., 0., s.w - 165. - 350., 48.],
            name(&self.media.path),
            13.,
            b.soft,
            0,
            false,
        );
        // Window buttons sit in the corner, as in any other window.
        let (max, icon, tip) = if s.full {
            ("full", "exit", l!("Exit Fullscreen  Esc", "退出全屏  Esc"))
        } else if s.max {
            ("max", "restore", l!("Restore", "还原"))
        } else {
            ("max", "max", l!("Maximize", "最大化"))
        };
        for (i, id, icon, tip) in [
            (1, "quit", "close", l!("Close", "关闭")),
            (2, max, icon, tip),
            (3, "min", "min", l!("Minimize", "最小化")),
        ] {
            b.tool(
                [s.w - i as f32 * CAPTION, 0., CAPTION, 48.],
                id,
                icon,
                false,
                tip,
            )
        }
        let x = s.w - 3. * CAPTION - 10.;
        b.bg([x, 15., 1., 18.], b.rail, 0.);
        let r = [x - 114., 8., 104., 32.];
        let on = s.panel == "settings";
        b.btn(r, "settings", "", on);
        b.icon([r[0] + 11., 15., 18., 18.], "sliders", on);
        b.text(
            [r[0] + 36., 8., 66., 32.],
            l!("Settings", "设置"),
            13.,
            if on { b.accent } else { b.fg },
            -1,
            true,
        );
        b.zone(r, "settings", l!("Settings  Ctrl+,", "设置  Ctrl+,"));
        if self.sys.newer {
            b.bg([r[0] + 95., 11., 6., 6.], alpha(b.accent, 255), 3.)
        }
        for (i, id, icon, on, tip) in [
            (
                1,
                "theme",
                if b.dark { "sun" } else { "moon" },
                false,
                l!("Switch Theme", "切换主题"),
            ),
            (2, "pin", "pin", s.pin, l!("Always on Top", "窗口置顶")),
        ] {
            b.tool(
                [r[0] - 2. - i as f32 * 38., 7., 34., 34.],
                id,
                icon,
                on,
                tip,
            )
        }
    }
}
const CAPTION: f32 = 46.;
pub fn mode_name(mode: usize) -> &'static str {
    match mode {
        0 => l!("Play in Order", "顺序播放"),
        1 => l!("Repeat Playlist", "列表循环"),
        2 => l!("Repeat One", "单个循环"),
        _ => l!("Shuffle", "随机播放"),
    }
}

impl Player {
    /// The logo comes first, where the start screen has it, and the rest comes up around it. All of
    /// it already works underneath.
    fn splash(&self, b: &mut Paint) {
        let (Some((logo, reveal)), Some([x, y, w, h])) = (b.motion.splash(), b.logo) else {
            return;
        };
        let base = b.base;
        let all = b.clip;
        b.fade(1. - reveal, [0., 0.], true, |b| {
            b.bg(all, alpha(base, 255), 0.);
            if logo > 0. {
                let small = (1. - logo) * 0.06;
                let r = [
                    x + w * small,
                    y + h * small,
                    w * (1. - 2. * small),
                    h * (1. - 2. * small),
                ];
                b.fade(logo, [0., 0.], true, |b| b.icon(r, "brand", false))
            }
        })
    }
    fn floating(&self, b: &mut Paint) {
        let s = &self.ui;
        let (key, dy) = if s.confirm.is_some() {
            ("confirm".to_owned(), 8.)
        } else if s.popup.is_some() {
            ("popup".to_owned(), -6.)
        } else if let Some((note, _)) = &s.note {
            (format!("note:{note}"), 8.)
        } else if s.tip_show && s.drag.is_none() {
            (format!("tip:{}", s.hover), 3.)
        } else {
            return;
        };
        let t = b.motion.enter(&key);
        b.fade(t, [0., dy], true, |b| self.floating_now(b))
    }
    fn floating_now(&self, b: &mut Paint) {
        let s = &self.ui;
        if let Some((id, lines)) = &s.confirm {
            let w = if lines.len() > 2 { 518. } else { 470. };
            let h = 100. + lines.len() as f32 * 27.;
            let x = (s.w - w) * 0.5;
            let y = (s.h - h) * 0.5;
            b.bg([0., 0., s.w, s.h], 0x00000065, 0.);
            b.zone([0., 0., s.w, s.h], "block", "");
            b.bg(
                [x, y, w, h],
                alpha(if b.dark { 0x202725 } else { 0xfafcfb }, 255),
                15.,
            );
            for (i, line) in lines.iter().enumerate() {
                b.text(
                    [x + 20., y + 16. + 27. * i as f32, w - 40., 26.],
                    *line,
                    if i == 0 { 17. } else { 14. },
                    if i == 0 { b.fg } else { b.soft },
                    -1,
                    i == 0,
                );
            }
            b.btn(
                [x + w - 224., y + h - 51., 92., 32.],
                "confirmNo",
                l!("Cancel", "取消"),
                false,
            );
            b.btn(
                [x + w - 124., y + h - 51., 106., 32.],
                "confirmYes",
                if id == "download" {
                    l!("Agree & Enable", "同意并启用")
                } else {
                    l!("OK", "确定")
                },
                true,
            )
        } else if let Some(p) = &s.popup {
            let [x, y, w, h] = p.rect;
            b.zone([0., 0., s.w, s.h], "cancel", "");
            b.bg(
                p.rect,
                alpha(if b.dark { 0x27302e } else { 0xfafcfb }, 254),
                12.,
            );
            b.zone(p.rect, "block", "");
            let count = p.rows();
            for (j, (id, t)) in p.choices.iter().enumerate().skip(p.offset).take(count) {
                let r = [x + 6., y + 6. + (j - p.offset) as f32 * 32., w - 12., 31.];
                let on = *id == p.selected;
                let glow = b.motion.glow(id, p.cursor.map_or(b.hot == id, |i| i == j));
                if glow > 0. || on {
                    let lit = motion::mix(b.hover & !255, b.hover, glow);
                    b.bg(r, if on { b.active } else { lit }, 7.)
                }
                b.text(
                    [r[0] + 10., r[1], w - 32., r[3]],
                    t,
                    b.fs.min(16.) - 1.,
                    if on { b.accent } else { b.fg },
                    -1,
                    on,
                );
                b.zone(r, id, t)
            }
            if count < p.choices.len() {
                let step = (h - 12.) / p.choices.len() as f32;
                b.bg(
                    [
                        x + w - 5.,
                        y + 6. + p.offset as f32 * step,
                        3.,
                        step * count as f32,
                    ],
                    b.rail,
                    2.,
                )
            }
        } else if let Some((note, _)) = &s.note {
            let width = (text_width(note, 14.) + 38.).min(s.w - 44.);
            let r = [(s.w - width) / 2., s.h - 138., width, 34.];
            b.bg(r, 0x101917ef, 11.);
            b.text(r, note, 14., 0xf3faf6, 0, true)
        } else if s.tip_show && s.drag.is_none() {
            let tip = s.hit(s.point).tip;
            if !tip.is_empty() {
                let width = (text_width(&tip, 12.) + 24.).min(s.w - 28.);
                let x = (s.point[0] - width / 2.).clamp(6., s.w - width - 6.);
                let y = if s.point[1] > 60. {
                    s.point[1] - 40.
                } else {
                    s.point[1] + 24.
                };
                let r = [x, y, width, 28.];
                b.bg(r, 0x101816f5, 7.);
                b.text([x + 8., y, width - 16., 28.], tip, 12., 0xeef7f3, 0, false)
            }
        }
    }
}
impl Render for Player {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.layout(w, cx);
        let name = field(&self.lib.prefs, "font");
        if self.sys.face.is_none() || self.sys.font_name != name {
            let face = look::resolve(name, cx);
            let actual = cx
                .text_system()
                .get_font_for_id(cx.text_system().resolve_font(&face));
            self.sys.font_name = name.to_owned();
            self.log(json!({"event":"font","name":self.sys.font_name,"family":face.family.to_string(),"weight":face.weight.0,"resolved":actual.map(|f|f.family.to_string())}));
            self.sys.face = Some(face);
        }
        if self.ui.reveal && self.ui.panel == "queue" {
            let mut y = 0.;
            let height = (self.ui.side[3] - 144.).max(1.);
            for r in &self.lib.rows {
                let h = crate::panels::row_height(r, num(&self.lib.prefs, "size") as f32);
                if let Row::File(i, _) = r
                    && self.lib.tab().items[*i] == self.media.path
                {
                    if y < self.ui.scroll || y + h > self.ui.scroll + height {
                        self.ui.scroll = (y - height * 0.4).max(0.)
                    }
                    break;
                }
                y += h;
            }
            self.ui.reveal = false;
        }
        let on = self.ui.animated && self.lib.prefs["animations"] == true;
        self.ui.motion.begin(on, Instant::now());
        let mut b = Paint::new(self);
        b.zone([0., 0., self.ui.w, self.ui.h], "video", "");
        self.bars(&mut b);
        let on = self.ui.info && self.media.loaded;
        let t = b.motion.switch("info", on);
        let card_limit = if t > 0. && self.media.loaded {
            b.fade(t, [-14., 0.], on, |b| self.card(b))
        } else {
            0.
        };
        let on = !self.ui.panel.is_empty();
        let t = b.motion.switch("panel", on);
        let (limit, request) = if t > 0. && self.ui.mini.is_none() {
            b.fade(t, [14., 0.], on, |b| self.side(b))
        } else {
            (0., None)
        };
        self.top_bar(&mut b);
        self.floating(&mut b);
        self.splash(&mut b);
        let hits = b.hits;
        let body = b.root;
        if self.ui.motion.end() {
            w.request_animation_frame()
        }
        if let Some(f) = request
            && !self.busy
            && self.media.waiting.is_none()
            && self.ui.seek.is_none()
        {
            self.busy = self
                .preview
                .send(json!({"value":f,"thumbnail":self.lib.prefs["thumbnails"]}))
                .is_ok()
        }
        let s = &mut self.ui;
        if s.scroll > limit || s.info_scroll > card_limit {
            s.scroll = s.scroll.min(limit);
            s.info_scroll = s.info_scroll.min(card_limit);
            cx.notify()
        }
        s.limit = limit;
        s.info_limit = card_limit;
        s.hits = hits;
        div()
            .id("player")
            .size_full()
            .relative()
            .font(self.sys.face.clone().unwrap())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::down))
            .on_mouse_move(cx.listener(Self::motion))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::up))
            .on_scroll(cx.listener(Self::wheel))
            .on_drop(
                cx.listener(|a, paths: &ExternalPaths, _, _| a.scan(paths.paths().to_vec(), false)),
            )
            .child(body)
    }
}
