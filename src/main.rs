#![windows_subsystem = "windows"]
#![recursion_limit = "256"] // serde_json expands the complete default preferences map.
use anyhow::Result;
use gpui::{
    App, Bounds, Context, Div, ExternalPaths, FocusHandle, ImageFrame, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, RenderImage, Window,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, div, img, prelude::*, px, rgb, rgba,
    size,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

// The 0.4.2 worker depends on exactly one Tao interface. Keep it unmodified,
// routing events into GPUI's async main-thread executor instead of a Tao loop.
extern crate self as tao;
pub mod event_loop {
    pub struct EventLoopProxy<T>(pub async_channel::Sender<T>);
    impl<T> EventLoopProxy<T> {
        pub fn send_event(&self, event: T) -> Result<(), async_channel::TrySendError<T>> {
            self.0.try_send(event)
        }
    }
}
#[macro_use]
mod i18n;
mod backdrop;
#[allow(dead_code)]
mod look;
#[allow(dead_code)]
mod mpv;
mod player;
#[allow(dead_code)]
mod vfg;

use event_loop::EventLoopProxy as Proxy;
use std::{
    collections::{HashMap, VecDeque},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
mod instance;
mod legacy;
mod mini;
mod motion;
mod picker;
mod preview;
mod render;
mod session;
#[allow(dead_code)]
mod shell;
mod update;
include!("files.rs");
mod library;
use library::*;
mod view;
use view::*;
mod controls;
mod engine;
mod panels;
mod placement;
mod settings;
type Pic = Arc<RenderImage>;
enum Msg {
    Scanned(u64, Result<Import>),
    Chosen(u64, Result<Vec<PathBuf>>),
    Send(Value),
    Open(Vec<PathBuf>),
    Backdrop(backdrop::Samples),
    Closed,
    Clock,
}
fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64()
        .or_else(|| field(v, k).parse().ok())
        .filter(|x: &f64| x.is_finite())
        .unwrap_or_default()
}
fn clock(t: f64) -> String {
    let t = t as u64;
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
#[derive(Default)]
struct Media {
    path: String,
    loaded: bool,
    paused: bool,
    ended: bool,
    pos: f64,
    dur: f64,
    opened: u64,
    tick: Value,
    info: Value,
    waiting: Option<(u64, Instant)>,
    queued: Option<(f64, bool)>,
    subtitles: Vec<String>,
    restore_tracks: Vec<(String, String)>,
    refine: bool,
    scrubbing: bool,
    resume_after_scrub: bool,
}
#[derive(Default)]
struct Browser {
    serial: u64,
    jobs: HashMap<u64, ScanJob>,
    picker: Option<picker::Pending>,
    mode: String,
}
#[derive(Default)]
struct System {
    fonts: Vec<String>,
    font_name: String,
    face: Option<gpui::Font>,
    installed: bool,
    download: Option<vfg::Download>,
    percent: u64,
    checking: bool,
    newer: bool,
    status: String,
    warning: String,
    thumb: bool,
    menu: bool,
}
struct Player {
    hwnd: isize,
    video: isize,
    dir: PathBuf,
    instance: instance::Instance,
    tx: mpsc::Sender<Value>,
    push: async_channel::Sender<Msg>,
    preview: mpsc::Sender<Value>,
    focus: FocusHandle,
    lib: Library,
    media: Media,
    sys: System,
    browser: Browser,
    ui: Ui,
    images: [Option<Pic>; 2],
    samples: backdrop::Samples,
    cache: HashMap<String, (Value, Option<Pic>)>,
    lru: VecDeque<String>,
    busy: bool,
    geometry: Option<(i32, i32, i32, i32, bool, bool, backdrop::Regions)>,
    closing: bool,
    log: Option<fs::File>,
    start: Instant,
    saved: Instant,
    last_info: Instant,
    dirty: bool,
    ticket: u64,
}
fn main() {
    i18n::set("auto");
    if env::args_os()
        .nth(1)
        .is_some_and(|a| a == "--native-picker")
    {
        if let (Some(mode), Some(path)) = (env::args_os().nth(2), env::args_os().nth(3)) {
            i18n::set(&env::args().nth(4).unwrap_or_default());
            let result = picker::select(&path.to_string_lossy(), &mode.to_string_lossy())
                .map_err(|e| e.to_string());
            let _ = serde_json::to_writer(std::io::stdout().lock(), &result);
        }
        return;
    }
    let dir = env::current_exe().unwrap().parent().unwrap().to_owned();
    let errors = dir.join("player-error.log");
    std::panic::set_hook(Box::new(move |p| {
        let _ = fs::write(&errors, p.to_string());
    }));
    unsafe { env::set_var("VSSCRIPT_PATH", dir.join("GlassVFG.dll")) }
    if let Err(e) = run(dir) {
        rfd::MessageDialog::new()
            .set_title("GlassPlayer")
            .set_description(format!("{e:#}"))
            .show();
    }
}
fn run(dir: PathBuf) -> Result<()> {
    match env::args_os().nth(1).as_deref().and_then(|a| a.to_str()) {
        Some("--register-player") => {
            let saved = env::var_os("LOCALAPPDATA")
                .and_then(|d| fs::read(Path::new(&d).join("GlassPlayer/settings.json")).ok())
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .unwrap_or_default();
            i18n::set(field(&saved["session"]["prefs"], "language"));
            return shell::install(&dir);
        }
        Some("--uninstall-components") => {
            shell::unregister_owned(&dir)?;
            vfg::uninstall(&dir);
            return Ok(());
        }
        _ => {}
    }
    let start = Instant::now();
    let data =
        PathBuf::from(env::var_os("LOCALAPPDATA").ok_or_else(|| anyhow::anyhow!("LOCALAPPDATA"))?)
            .join("GlassPlayer");
    let test = env::var_os("GLASSPLAYER_TEST")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute());
    let data = test.clone().unwrap_or(data);
    if env::args_os()
        .nth(1)
        .is_some_and(|a| a == "--migrate-legacy")
    {
        legacy::clean(&dir, &data);
        return Ok(());
    }
    fs::create_dir_all(&data)?;
    let file = data.join("settings.json");
    let state = if file.exists() {
        serde_json::from_slice(&fs::read(&file)?)?
    } else {
        json!({})
    };
    let force = env::args_os().nth(1).is_some_and(|a| a == "--new-window");
    let paths: Vec<_> = env::args_os()
        .skip(if force { 2 } else { 1 })
        .filter_map(|p| std::path::absolute(p).ok())
        .collect();
    let new = force
        || state["session"]["prefs"]["externalOpen"] != "current"
            && paths.iter().any(|p| {
                p.is_dir()
                    || p.extension().is_some_and(|e| {
                        VIDEO.contains(&e.to_string_lossy().to_lowercase().as_str())
                    })
            });
    let Some(lock) = instance::acquire(&data, &paths, new)? else {
        return Ok(());
    };
    let mut lib = Library::new(file, state, !lock.secondary);
    i18n::set(field(&lib.prefs, "language"));
    let installed = vfg::installed(&dir);
    if lib.state["session"]["prefs"]["interpolator"].is_null()
        && lib.prefs["vfg"] == true
        && installed
    {
        lib.prefs["interpolator"] = json!("vfg");
    }
    lib.prefs["multiple"] = json!(vfg::factor(&lib.prefs));
    for key in ["rifeQuality", "mvtoolsQuality"] {
        lib.prefs[key] = json!(vfg::quality_cap(&lib.prefs[key]));
    }
    if !installed && lib.prefs["interpolator"] == "vfg" {
        lib.prefs["vfg"] = json!(false)
    }
    let log = if test.is_some() {
        Some(fs::File::create(
            data.join(format!("{}.jsonl", std::process::id())),
        )?)
    } else {
        None
    };
    let sys = System {
        installed,
        thumb: shell::enabled(),
        menu: shell::has_menu(&dir),
        ..Default::default()
    };
    gpui::Application::with_platform(std::rc::Rc::new(
        gpui_platform_windows::WindowsPlatform::new(false)?,
    ))
    .run(move |cx: &mut App| {
        cx.set_text_rendering_mode(gpui::TextRenderingMode::Grayscale);
        let bounds = Bounds::centered(None, size(px(1120.), px(756.)), cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(680.), px(450.))),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        };
        cx.open_window(opts, move |w, cx| {
            w.set_window_title("GlassPlayer 1.1.0");
            let RawWindowHandle::Win32(handle) =
                HasWindowHandle::window_handle(&*w).unwrap().as_raw()
            else {
                unreachable!()
            };
            let hwnd = handle.hwnd.get();
            look::cloak(hwnd, true);
            placement::restore(hwnd, w, &lib.state["window"], lock.secondary);
            unsafe {
                let module =
                    windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
                let icon = LoadIconW(module, std::ptr::without_provenance(1));
                if !icon.is_null() {
                    SendMessageW(hwnd as _, WM_SETICON, ICON_BIG as _, icon as _);
                    SendMessageW(hwnd as _, WM_SETICON, ICON_SMALL as _, icon as _);
                }
            }
            let video = unsafe {
                CreateWindowExW(
                    0,
                    windows_sys::w!("STATIC"),
                    std::ptr::null(),
                    WS_CHILD | WS_DISABLED | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | 4,
                    0,
                    0,
                    1,
                    1,
                    hwnd as _,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                ) as isize
            };
            assert_ne!(
                video,
                0,
                "{}",
                l!("Could not create the video window", "无法创建视频子窗口")
            );

            rf_glass::set_opening(hwnd, true);
            look::look(hwnd, &lib.prefs, w.is_maximized());
            let (tx, rx) = mpsc::channel();
            let (push, messages) = async_channel::unbounded();
            let preview = preview::worker(dir.clone(), Proxy(push.clone()));
            instance::listen(data, Proxy(push.clone()));
            let worker = push.clone();
            let root = dir.clone();
            thread::spawn(move || {
                if let Err(e) = player::run(video, root, rx, Proxy(worker.clone())) {
                    let _ =
                        worker.try_send(Msg::Send(json!({"event":"fatal","text":e.to_string()})));
                }
                let _ = worker.try_send(Msg::Closed);
            });
            let timer = push.clone();
            thread::spawn(move || {
                loop {
                    thread::sleep(Duration::from_millis(180));
                    if timer.try_send(Msg::Clock).is_err() {
                        break;
                    }
                }
            });
            cx.new(|cx: &mut Context<Player>| {
                let focus = cx.focus_handle();
                w.focus(&focus, cx);
                let mut me = Player {
                    hwnd,
                    video,
                    dir,
                    instance: lock,
                    tx,
                    push,
                    preview,
                    focus,
                    lib,
                    media: Media::default(),
                    sys,
                    browser: Browser::default(),
                    ui: Ui::default(),
                    images: Default::default(),
                    samples: Default::default(),
                    cache: HashMap::new(),
                    lru: VecDeque::new(),
                    busy: false,
                    geometry: None,
                    closing: false,
                    log,
                    start,
                    saved: start,
                    last_info: start,
                    dirty: false,
                    ticket: 0,
                };
                let weak = cx.weak_entity();
                w.on_window_should_close(cx, move |_, cx| {
                    let _ = weak.update(cx, |a, _| a.close());
                    false
                });
                cx.observe_window_activation(w, |a, w, cx| {
                    a.ui.animated = motion::wanted();
                    if w.is_window_active() {
                        a.instance.focused();
                        a.save("focus")
                    } else {
                        a.ui.popup = None;
                        a.ui.drag = None;
                        a.end_scrub(false);
                        a.ui.top = false;
                        a.ui.tip_since = None;
                        a.ui.tip_show = false
                    }
                    cx.notify()
                })
                .detach();
                cx.spawn_in(w, async move |this, cx| {
                    while let Ok(msg) = messages.recv().await {
                        if this
                            .update_in(cx, |a, w, cx| a.receive(msg, w, cx))
                            .is_err()
                        {
                            break;
                        }
                    }
                })
                .detach();
                me.config();
                me.send(json!({"op":"volume","value":me.lib.prefs["volume"]}));
                me.send(json!({"op":"speed","value":me.lib.prefs["speed"]}));
                me.ui.animated = motion::wanted();
                if paths.is_empty() {
                    me.ui.motion.start_splash(Instant::now());
                    // With nothing to list, the start screen has one thing to do.
                    let queue = me.lib.tabs.iter().any(|t| !t.items.is_empty());
                    let view = field(&me.lib.prefs, "startupPanel");
                    if queue || view != "queue" {
                        me.ui.panel = view.into()
                    }
                } else {
                    me.scan(paths, false)
                }
                if me.lib.primary && me.lib.prefs["autoUpdate"] == true && test.is_none() {
                    me.check_updates()
                }
                me
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
    Ok(())
}
