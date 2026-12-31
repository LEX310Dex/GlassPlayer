use super::*;
use crate::settings::choices;
use std::process::Command;
fn combo(e: &KeyDownEvent) -> String {
    let k = &e.keystroke;
    let m = k.modifiers;
    let name = match k.key.as_str() {
        "space" => " ",
        "escape" => "Escape",
        "enter" => "Enter",
        "pageup" | "page-up" => "PageUp",
        "pagedown" | "page-down" => "PageDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "backspace" => "Backspace",
        "delete" => "Delete",
        "tab" => "Tab",
        "comma" => ",",
        "period" => ".",
        "[" | "bracketleft" => "[",
        "]" | "bracketright" => "]",
        s => &s.to_uppercase(),
    };
    format!(
        "{}{}{}{}",
        if m.control { "Ctrl+" } else { "" },
        if m.alt { "Alt+" } else { "" },
        if m.shift { "Shift+" } else { "" },
        name
    )
}
fn action(key: &str) -> &'static str {
    match key {
        "Ctrl+O" => "open",
        "Ctrl+," => "settings",
        " " => "play",
        "F" | "F11" => "full",
        "M" => "mute",
        "S" => "stop",
        "T" => "tracks",
        "H" => "history",
        "L" => "queue",
        "I" => "info",
        "P" => "pop",
        "PageUp" => "prev",
        "PageDown" => "next",
        "," => "prevFrame",
        "." => "nextFrame",
        _ => "",
    }
}
fn preset(k: &str) -> Option<usize> {
    k.strip_prefix("preset").and_then(|s| s.parse().ok())
}
fn confirmation(op: &str) -> Option<Vec<&'static str>> {
    Some(match op {
        "clear" => vec![
            l!("Remove the current list?", "移除当前列表？"),
            l!(
                "Only the list entries go. Your video files stay on disk.",
                "仅移除播放列表中的记录，本地视频会保留。"
            ),
        ],
        "clearHistory" => vec![
            l!("Clear playback history?", "清空播放历史？"),
            l!(
                "Clears history and progress. Your video files stay on disk.",
                "将清除播放记录与进度，本地视频会保留。"
            ),
        ],
        "reset" => vec![
            l!("Restore default settings?", "恢复播放器的默认设置？"),
            l!(
                "Your playlists and history are kept.",
                "保留播放列表和历史记录。"
            ),
        ],
        "toggle:menu" => vec![
            l!("Change the File Explorer menu?", "更改资源管理器右键菜单？"),
            l!(
                "Changes \"Open in GlassPlayer\" for the current user.",
                "更改当前用户的「在 GlassPlayer 中打开」菜单。"
            ),
        ],
        "toggle:thumb" => vec![
            l!(
                "Change Windows video thumbnails?",
                "更改 Windows 视频缩略图？"
            ),
            l!(
                "Replaces the current handler. Turn off to restore it.",
                "启用后会替代当前处理器，关闭时可恢复。"
            ),
        ],
        "defaults" => vec![
            l!(
                "Register GlassPlayer as a player?",
                "将 GlassPlayer 注册为候选播放器？"
            ),
            l!(
                "Then choose the default app in Windows Settings.",
                "继续后，请在 Windows 设置中选择默认应用。"
            ),
        ],
        "unregister" => vec![
            l!(
                "Remove GlassPlayer from Windows?",
                "撤销 GlassPlayer 的系统集成？"
            ),
            l!(
                "Removes the menu, Open with and thumbnail entries.",
                "将移除右键菜单、打开方式和缩略图注册。"
            ),
        ],
        "download" => vec![
            l!("Download and enable NVIDIA VFG?", "下载并开启 NVIDIA VFG？"),
            l!(
                "For RTX 40 / 50 series. 179.1 MiB download, 204 MiB installed.",
                "适用于 RTX 40 / 50 系列。下载约 179.1 MiB，安装约 204 MiB。"
            ),
            l!(
                "\"Agree & Enable\" accepts the NVIDIA Software License,",
                "点击「同意并启用」表示接受 NVIDIA 软件许可、"
            ),
            l!(
                "the AI product terms and the Open Model License.",
                "AI 产品专用条款和开放模型许可。"
            ),
            l!(
                "Details: licenses/NVIDIA-VFG.txt in the install folder.",
                "许可详情见安装目录内的 licenses/NVIDIA-VFG.txt。"
            ),
        ],
        _ => return None,
    })
}
impl Player {
    pub fn enter_mini(&mut self, from_fullscreen: bool) {
        self.save("");
        self.panel("");
        self.ui.info = false;
        self.ui.top = false;
        self.ui.hover.clear();
        let video = &self.media.info;
        let size = mini::fit(num(video, "width"), num(video, "height"));
        let before = from_fullscreen.then_some(&self.lib.state["window"]);
        self.ui.mini = Some(mini::enter(self.hwnd, size, self.ui.mini_last, before))
    }
    pub fn leave_mini(&mut self) {
        if let Some(m) = self.ui.mini.take() {
            self.ui.hover.clear();
            self.ui.tip_show = false;
            self.ui.mini_last = Some(mini::leave(self.hwnd, m, self.ui.pin))
        }
    }
    pub fn panel(&mut self, p: &str) {
        self.ui.panel = p.into();
        self.ui.input.clear();
        self.ui.scroll = 0.;
        self.ui.binding.clear();
        self.ui.edit.clear();
        self.ui.popup = None;
        if p == "queue" {
            self.ui.reveal = true
        }
        if p == "settings" && self.sys.fonts.is_empty() {
            self.sys.fonts = look::fonts().into_iter().collect()
        }
        if p == "tracks" {
            self.send(json!({"op":"info"}))
        }
        if self.ui.full || self.ui.borderless {
            self.ui.wake = Some(Instant::now())
        }
    }
    fn volume(&mut self, n: f64) {
        let v = n.clamp(0., 200.).round();
        self.lib.prefs["volume"] = json!(v);
        self.send(json!({"op":"volume","value":v}));
        self.dirty = true
    }
    fn speed(&mut self, s: f64) {
        let s = s.clamp(0.25, 4.);
        self.lib.prefs["speed"] = json!(s);
        self.send(json!({"op":"speed","value":s}));
        self.save("speed");
        self.toast(lf!("Speed  {s}×", "播放速度  {s}×"))
    }
    pub fn change(&mut self, k: &str, v: Value, w: &mut Window) {
        if k == "speed" {
            self.speed(v.as_f64().unwrap_or(1.));
            return;
        }
        if k == "interpolator" {
            let p = &mut self.lib.prefs;
            let old = field(p, k).to_owned();
            let next = v.as_str().unwrap_or("vfg");
            if !p["engineFactors"].is_object() {
                p["engineFactors"] = json!({});
            }
            p["engineFactors"][&old] = json!(vfg::factor(p));
            p["multiple"] = p["engineFactors"][next]
                .as_i64()
                .map_or(json!(2), |m| json!(m));
        }
        if k != "reset" {
            self.lib.prefs[k] = v;
        }
        if matches!(k, "language" | "reset") {
            i18n::set(field(&self.lib.prefs, "language"));
            self.sys.status.clear();
            // The entry in File Explorer is written in the language too.
            if shell::has_menu(&self.dir)
                && let Err(e) = shell::player(&self.dir, true)
            {
                self.toast(e.to_string())
            }
        }
        if matches!(k, "multiple" | "interpolator") {
            self.lib.prefs["multiple"] = json!(vfg::factor(&self.lib.prefs));
        }
        if matches!(
            k,
            "glass" | "dark" | "frost" | "tint" | "refraction" | "saturation" | "reset"
        ) {
            look::look(self.hwnd, &self.lib.prefs, self.ui.max)
        }
        let switching_active_engine = k == "interpolator" && self.lib.prefs["vfg"] == true;
        if k == "interpolator" {
            self.sys.warning.clear();
        }
        if k == "interpolator" && self.lib.prefs[k] == "vfg" && !self.sys.installed {
            self.lib.prefs["vfg"] = json!(false);
        }
        if k == "reset" {
            self.volume(70.);
            self.send(json!({"op":"speed","value":1.}))
        }
        if matches!(k, "hw" | "hdr" | "vsr" | "rtx" | "vfg" | "reset")
            || switching_active_engine
            || self.lib.prefs["vfg"] == true
                && matches!(
                    k,
                    "fpsLimit"
                        | "resLimit"
                        | "multiple"
                        | "adaptiveVfg"
                        | "rifeQuality"
                        | "mvtoolsQuality"
                )
        {
            self.sys.warning.clear();
            if !self.media.path.is_empty() {
                self.send(json!({"op":"stop"}))
            }
            self.config();
            if !self.media.path.is_empty() {
                let subs = std::mem::take(&mut self.media.subtitles);
                let mut tracks = std::mem::take(&mut self.media.restore_tracks);
                for (op, key) in [("audio", "aid"), ("sub", "sid")] {
                    let v = field(&self.media.info, key);
                    if !v.is_empty() {
                        tracks.push((op.to_string(), v.to_string()))
                    }
                }
                self.play(
                    self.media.path.clone(),
                    Some(self.media.pos),
                    self.media.paused,
                    w,
                );
                self.media.subtitles = subs;
                self.media.restore_tracks = tracks;
            }
        }
        if k == "autoUpdate" && self.lib.prefs[k] == true {
            self.check_updates()
        }
        self.save(k)
    }
    pub fn picked(&mut self, files: Vec<PathBuf>) {
        if files.is_empty() {
            return;
        }
        let mode = self.browser.mode.clone();
        self.panel(match mode.as_str() {
            "sub" => "tracks",
            "append" | "folder" => "queue",
            _ => "",
        });
        self.scan(files, matches!(mode.as_str(), "append" | "folder"))
    }
    /// The file window of Windows, in the folder of the video that was played last.
    fn choose(&mut self, mode: &str) {
        if self
            .browser
            .picker
            .as_ref()
            .is_some_and(picker::Pending::fresh)
        {
            return;
        }
        let path = if self.media.path.is_empty() {
            self.lib.history.first().map_or("", |e| e.path.as_str())
        } else {
            &self.media.path
        };
        let dir = Path::new(path)
            .parent()
            .filter(|p| p.is_dir())
            .map_or(String::new(), |p| p.to_string_lossy().into_owned());
        self.browser.serial += 1;
        self.browser.mode = mode.into();
        match picker::start(self.browser.serial, &dir, mode, self.push.clone()) {
            Ok(job) => self.browser.picker = Some(job),
            Err(e) => self.toast(lf!(
                "Could not open the file window · {e}",
                "无法打开文件选择窗口 · {e}"
            )),
        }
    }
    fn popup(&mut self, list: Vec<(String, String)>, selected: String, width: f32) {
        if list.is_empty() {
            return;
        }
        let s = &mut self.ui;
        let n = list.len().min(((s.h - 36.) / 32.) as usize).clamp(1, 13);
        let h = n as f32 * 32. + 12.;
        let i = list.iter().position(|(id, _)| id == &selected).unwrap_or(0);
        let pos = i.saturating_sub(n / 2).min(list.len() - n);
        let x = (s.point[0] - width / 2.).clamp(8., (s.w - width - 8.).max(8.));
        let y = if s.point[1] + h < s.h - 8. {
            s.point[1]
        } else {
            (s.point[1] - h).max(8.)
        };
        let mut lines = 3u32;
        unsafe {
            SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, (&raw mut lines).cast(), 0);
        }
        s.popup = Some(Popup {
            choices: list,
            selected,
            rect: [x, y, width, h],
            offset: pos,
            scroll_rows: pos as f32,
            lines_per_notch: lines.max(1) as f32,
            cursor: None,
        });
    }
    fn options(&mut self, k: &str) {
        let values = match k {
            "speed" | "fast" => self
                .rates()
                .into_iter()
                .filter(|v| k != "fast" || *v != 1.)
                .map(|v| (json!(v), format!("{v}×")))
                .collect(),
            "font" => self
                .sys
                .fonts
                .iter()
                .map(|f| (json!(f), f.clone()))
                .collect(),
            _ => choices(k, field(&self.lib.prefs, "interpolator")),
        };
        let selected = format!("set:{k}:{}", self.lib.prefs[k]);
        self.popup(
            values
                .into_iter()
                .map(|(v, t)| (format!("set:{k}:{v}"), t))
                .collect(),
            selected,
            match k {
                "speed" => 112.,
                "font" => 265.,
                _ => 213.,
            },
        )
    }
    fn system(&mut self, k: &str) -> Result<()> {
        let dir = &self.dir;
        match k {
            "menu" => shell::player(dir, !self.sys.menu)?,
            "thumb" => shell::register(dir, !self.sys.thumb)?,
            "defaults" => {
                shell::player(dir, self.sys.menu)?;
                shell::default_apps()?
            }
            "unregister" => shell::unregister_owned(dir)?,
            _ => return Ok(()),
        }
        self.sys.thumb = shell::enabled();
        self.sys.menu = shell::has_menu(dir);
        self.toast(l!("Windows integration updated", "已更新系统集成"));
        Ok(())
    }
    fn download(&mut self) {
        if self.sys.download.is_some() {
            return;
        }
        self.sys.percent = 0;
        self.sys.download = Some(vfg::Download::start(
            self.dir.clone(),
            Proxy(self.push.clone()),
        ))
    }
    fn reveal(&mut self, path: String) {
        if Path::new(&path).is_absolute() && Path::new(&path).is_file() {
            let _ = Command::new("explorer.exe")
                .arg(format!("/select,{path}"))
                .spawn();
        } else {
            self.toast(l!("File not found", "找不到此文件"))
        }
    }
    fn commit_edit(&mut self, w: &mut Window) {
        let k = std::mem::take(&mut self.ui.edit);
        let input = std::mem::take(&mut self.ui.input);
        if input.is_empty() {
            return;
        }
        if let Some(i) = preset(&k) {
            if let Ok(v) = input.parse::<f64>()
                && (0.25..=4.).contains(&v)
            {
                self.lib.prefs["presets"][i]["speed"] = json!((v * 100.).round() / 100.);
                self.save("")
            } else {
                self.toast(l!(
                    "Enter a value from 0.25 to 4",
                    "请输入 0.25 到 4 之间的数值"
                ))
            }
        } else if let Ok(v) = input.parse::<u32>()
            && (1..=600).contains(&v)
        {
            self.change(&k, json!(v), w)
        } else {
            self.toast(l!(
                "Enter a whole number from 1 to 600",
                "请输入 1 到 600 之间的整数"
            ))
        }
    }
    fn act(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.closing {
            return;
        }
        if self.log.is_some() {
            self.log(json!({"event":"action","id":id}))
        }
        let id =
            if id == "toggle:vfg" && self.lib.prefs["interpolator"] == "vfg" && !self.sys.installed
            {
                "download"
            } else {
                id
            };
        let pending = self.ui.confirm.take();
        let id = if let Some((ref action, _)) = pending {
            cx.notify();
            if id != "confirmYes" {
                return;
            }
            action.as_str()
        } else if let Some(lines) = confirmation(id) {
            self.ui.popup = None;
            self.ui.confirm = Some((id.to_owned(), lines));
            cx.notify();
            return;
        } else {
            id
        };
        let (op, arg) = id.split_once(':').unwrap_or((id, ""));
        let i = arg.parse::<usize>().unwrap_or_default();
        self.ui.popup = None;
        if op != "bind" {
            self.ui.binding.clear()
        }
        match op {
            "cancel" | "block" | "" => {}
            "min" => w.minimize_window(),
            "max" => {
                self.save("");
                w.zoom_window()
            }
            "quit" => self.close(),
            "move" => w.start_window_move(),
            "pin" => {
                self.ui.pin = !self.ui.pin;
                unsafe {
                    SetWindowPos(
                        self.hwnd as _,
                        if self.ui.pin {
                            HWND_TOPMOST
                        } else {
                            HWND_NOTOPMOST
                        },
                        0,
                        0,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
                    );
                }
            }
            "pop" => {
                if self.ui.mini.is_some() {
                    self.leave_mini()
                } else if !self.media.loaded {
                    self.toast(l!("Open a video first", "请先打开视频"))
                } else if self.ui.full {
                    self.ui.mini_next = true;
                    w.toggle_fullscreen()
                } else {
                    self.enter_mini(false)
                }
            }
            // These need the whole window.
            "full" | "info" | "settings" | "tracks" | "queue" | "history"
                if self.ui.mini.is_some() =>
            {
                self.leave_mini()
            }
            "theme" => self.change("dark", json!(self.lib.prefs["dark"] != true), w),
            "full" => {
                if !self.media.path.is_empty() || self.ui.full {
                    if !self.ui.full {
                        self.save("");
                        self.panel("");
                        self.ui.top = false;
                        self.ui.info = false;
                        self.ui.note = None;
                        self.ui.wake = None
                    }
                    w.toggle_fullscreen()
                }
            }
            "info" => {
                if self.media.loaded {
                    self.ui.info = !self.ui.info;
                    self.ui.info_scroll = 0.;
                    self.send(json!({"op":"info"}))
                } else {
                    self.toast(l!("Open a video first", "请先打开视频"))
                }
            }
            "fold" => {
                self.ui.folded = !self.ui.folded;
                self.ui.info_scroll = 0.
            }
            "more" => {
                self.ui.more = !self.ui.more;
                self.ui.info_scroll = 0.
            }
            "reveal" => self.reveal(self.media.path.clone()),
            "settings" | "tracks" | "queue" | "history" if arg.is_empty() => {
                if self.ui.panel == op {
                    self.panel("")
                } else {
                    self.panel(op)
                }
            }
            "dismiss" => self.panel(""),
            "section" => {
                self.ui.section = i;
                self.ui.scroll = 0.
            }
            "mode" => {
                let j = (num(&self.lib.prefs, "mode") as usize + 1) % 4;
                self.change("mode", json!(j), w);
                self.toast(mode_name(j))
            }
            "prev" | "next" => self.skip(if op == "prev" { -1 } else { 1 }, false, w),
            "play" => {
                if self.media.ended {
                    self.play(self.media.path.clone(), Some(0.), false, w)
                } else if self.media.loaded {
                    self.send(json!({"op":"pause"}))
                } else if let Some(f) = self
                    .lib
                    .history
                    .first()
                    .filter(|e| self.lib.tab().items.contains(&e.path))
                    .map(|e| &e.path)
                    .or_else(|| self.lib.tab().items.first())
                {
                    self.play(f.clone(), None, false, w)
                } else {
                    self.act("open", w, cx)
                }
            }
            "stop" => self.stop(w),
            "mute" | "nextFrame" | "prevFrame" | "audio" | "sub" => {
                self.send(json!({"op":op,"value":arg}))
            }
            "open" | "append" | "folder" => self.choose(op),
            "subfile" => self.choose("sub"),
            "listMenu" => {
                let tab = self.lib.tab();
                let mut list = vec![(
                    "toggle:thumbnails".to_string(),
                    if self.lib.prefs["thumbnails"] == true {
                        l!("Hide Thumbnails", "隐藏缩略图")
                    } else {
                        l!("Show Thumbnails", "显示缩略图")
                    }
                    .to_string(),
                )];
                if self.lib.rows.iter().any(|r| matches!(r, Row::Folder(..))) {
                    list.push((
                        "expand".into(),
                        if tab.expanded.is_empty() {
                            l!("Expand All Folders", "全部展开")
                        } else {
                            l!("Collapse All Folders", "全部收起")
                        }
                        .into(),
                    ))
                }
                if !tab.items.is_empty() || !tab.root.is_empty() {
                    list.push(("clear".into(), l!("Clear List", "清空列表").into()))
                }
                self.popup(list, String::new(), 195.)
            }
            "cancelScan" => {
                self.browser.jobs.clear();
                self.toast(l!("Scan cancelled", "已取消扫描"));
            }
            "tab" => {
                self.lib.select(i);
                self.ui.scroll = 0.;
                self.save("")
            }
            "allTabs" => self.popup(
                self.lib
                    .tabs
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        (
                            format!("tab:{i}"),
                            if i == 0 {
                                l!("Quick List", "临时列表").into()
                            } else {
                                t.root.clone()
                            },
                        )
                    })
                    .collect(),
                format!("tab:{}", self.lib.sel),
                300.,
            ),
            "clear" => {
                self.lib.remove_tab();
                self.ui.scroll = 0.;
                self.save("")
            }
            "branch" => {
                if let Some(Row::Folder(k, _, _, _)) = self.lib.rows.get(i) {
                    let ex = &mut self.lib.tabs[self.lib.sel].expanded;
                    if !ex.remove(k) {
                        ex.insert(k.clone());
                    }
                    self.lib.refresh();
                    self.save("")
                }
            }
            "expand" => {
                let t = &mut self.lib.tabs[self.lib.sel];
                if t.expanded.is_empty() {
                    for f in t.items.clone() {
                        t.reveal(&f)
                    }
                } else {
                    t.expanded.clear()
                }
                self.lib.refresh();
                self.ui.scroll = 0.;
                self.save("")
            }
            "file" => {
                if let Some(f) = self.lib.tab().items.get(i) {
                    self.play(f.clone(), None, false, w)
                }
            }
            "menu" => {
                if let Some(f) = self.lib.tab().items.get(i) {
                    self.ui.context = f.clone();
                    self.popup(
                        [
                            ("here", l!("Play in This Window", "在当前窗口播放")),
                            ("new", l!("Open in New Window", "在新窗口打开")),
                            ("show", l!("Show in Folder", "在文件夹中显示")),
                            ("remove", l!("Remove from List", "从列表移除")),
                        ]
                        .map(|(k, t)| (k.into(), t.into()))
                        .into(),
                        String::new(),
                        185.,
                    )
                }
            }
            "here" => self.play(self.ui.context.clone(), None, false, w),
            "new" => {
                self.save("");
                if Command::new(self.dir.join("GlassPlayer.exe"))
                    .arg("--new-window")
                    .arg(&self.ui.context)
                    .spawn()
                    .is_err()
                {
                    self.toast(l!("Could not open a new window", "无法启动新窗口"))
                }
            }
            "show" => self.reveal(self.ui.context.clone()),
            "remove" => {
                self.lib.tabs[self.lib.sel]
                    .items
                    .retain(|f| *f != self.ui.context);
                self.lib.refresh();
                self.save("")
            }
            "history" => {
                if let Some(h) = self.lib.history.get(i) {
                    let f = h.path.clone();
                    if let Some(i) = self.lib.locate(&f) {
                        self.lib.select(i)
                    } else {
                        self.lib.tabs[0].add(vec![f.clone()]);
                        self.lib.select(0)
                    }
                    self.play(f, None, false, w)
                }
            }
            "clearHistory" => {
                self.lib.history.clear();
                self.save("")
            }
            "removeHistory" => {
                if i < self.lib.history.len() {
                    self.lib.history.remove(i);
                    self.save("")
                }
            }
            "pick" => self.options(arg),
            "set" => {
                if let Some((k, raw)) = arg.split_once(':')
                    && let Ok(value) = serde_json::from_str(raw)
                {
                    self.change(k, value, w)
                }
            }
            "toggle" => match arg {
                "menu" | "thumb" => {
                    if let Err(e) = self.system(arg) {
                        self.toast(e.to_string())
                    }
                }
                "glass" => {
                    self.change("glass", json!(self.lib.prefs["glass"] != true), w);
                    self.update_images(w, cx)
                }
                _ => self.change(arg, json!(self.lib.prefs[arg] != true), w),
            },
            "terms" => {
                let _ = Command::new("notepad.exe")
                    .arg(self.dir.join("licenses/NVIDIA-VFG.txt"))
                    .spawn();
            }
            "download" => self.download(),
            "cancelDownload" => {
                if let Some(d) = &self.sys.download {
                    d.cancel()
                }
            }
            "edit" => {
                self.ui.edit = arg.into();
                self.ui.input.clear()
            }
            "bind" => self.ui.binding = arg.into(),
            "addRate" => {
                if let Some(rows) = self.lib.prefs["presets"].as_array_mut() {
                    self.ui.edit = format!("preset{}", rows.len());
                    self.ui.input.clear();
                    rows.push(json!({"speed":1.5,"key":""}));
                    self.ui.scroll = self.ui.limit + 39.;
                    self.save("")
                }
            }
            "delete" => {
                if let Some(rows) = self.lib.prefs["presets"].as_array_mut()
                    && i < rows.len()
                {
                    rows.remove(i);
                    self.save("")
                }
            }
            "update" => self.check_updates(),
            "home" | "releases" => {
                if let Err(e) = update::browse(op == "releases") {
                    self.toast(e.to_string())
                }
            }
            "defaults" | "unregister" => {
                if let Err(e) = self.system(op) {
                    self.toast(e.to_string())
                }
            }
            "reset" => {
                self.lib.prefs = defaults();
                self.change("reset", Value::Null, w);
                self.update_images(w, cx);
                self.toast(l!("Default settings restored", "已恢复默认设置"))
            }
            _ => {}
        }
        cx.notify()
    }
}

impl Player {
    pub fn key_down(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = combo(e);
        let k = k.as_str();
        if self.log.is_some() {
            self.log(json!({"event":"key","key":k}))
        }
        cx.notify();
        if self.ui.confirm.is_some() {
            if k == "Escape" {
                self.ui.confirm = None;
            }
            return;
        }
        if !self.ui.edit.is_empty() {
            match k {
                "Escape" => {
                    self.ui.edit.clear();
                    self.ui.input.clear()
                }
                "Enter" => self.commit_edit(w),
                "Backspace" => {
                    self.ui.input.pop();
                }
                "Ctrl+V" => {
                    if let Some(t) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        self.ui.input = t.trim().to_owned()
                    }
                }
                _ => {
                    if let Some(c) = &e.keystroke.key_char
                        && self.ui.input.len() < 32768
                    {
                        self.ui.input.push_str(c)
                    } else if k.len() == 1 {
                        self.ui.input.push_str(k)
                    }
                }
            }
            return;
        }
        if !self.ui.binding.is_empty() {
            let bind = std::mem::take(&mut self.ui.binding);
            let idx = preset(&bind);
            let p = &mut self.lib.prefs;
            if k == "Escape" {
                return;
            }
            if k == "Delete"
                && let Some(i) = idx
            {
                p["presets"][i]["key"] = json!("")
            } else if !action(k).is_empty()
                || matches!(
                    k,
                    "Tab"
                        | "ArrowUp"
                        | "ArrowDown"
                        | "ArrowLeft"
                        | "ArrowRight"
                        | "Shift+ArrowLeft"
                        | "Shift+ArrowRight"
                        | "Ctrl+ArrowLeft"
                        | "Ctrl+ArrowRight"
                        | "Ctrl+Shift+ArrowLeft"
                        | "Ctrl+Shift+ArrowRight"
                        | "Alt+F4"
                )
                || ["up", "down", "normal", "toggle"]
                    .iter()
                    .any(|&a| a != bind && p[a] == k)
                || p["presets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .any(|(j, a)| Some(j) != idx && a["key"] == k)
            {
                self.toast(l!("That shortcut is already in use", "快捷键已占用"));
                return;
            } else if let Some(i) = idx {
                p["presets"][i]["key"] = json!(k)
            } else {
                p[&bind] = json!(k)
            }
            self.save("");
            return;
        }
        if let Some(p) = &mut self.ui.popup {
            if k == "Enter"
                && let Some(i) = p.cursor
            {
                let id = p.choices[i].0.clone();
                self.act(&id, w, cx);
                return;
            }
            let step = match k {
                "ArrowUp" => -1,
                "ArrowDown" => 1,
                "PageUp" => -(p.rows() as isize),
                "PageDown" => p.rows() as isize,
                _ => 0,
            };
            if step != 0 {
                p.navigate(step);
                return;
            }
        }
        if k == "Escape" {
            if self.ui.popup.take().is_some() {
                return;
            }
            if self.ui.mini.is_some() {
                self.leave_mini()
            } else if !self.ui.panel.is_empty() {
                self.panel("")
            } else if self.ui.info {
                self.ui.info = false
            } else if self.ui.full {
                self.act("full", w, cx)
            }
            return;
        }
        self.ui.popup = None;
        let p = &self.lib.prefs;
        if let Some(d) = jump_distance(k, p) {
            self.seek(
                self.media.pos + d,
                (p["seekMode"] == "fast") != e.keystroke.modifiers.shift,
                d,
            );
            return;
        }
        if let Some(v) = p["presets"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|row| row["key"] == k)
        {
            self.speed(num(v, "speed"));
            return;
        }
        let speed = num(p, "speed");
        if p["normal"] == k {
            self.speed(1.)
        } else if p["toggle"] == k {
            let fast = num(p, "fast");
            self.speed(if speed == fast { 1. } else { fast })
        } else if p["up"] == k || p["down"] == k {
            let rates = self.rates();
            let i = rates.iter().position(|v| *v == speed).unwrap_or(0);
            self.speed(
                rates[if p["up"] == k {
                    (i + 1).min(rates.len() - 1)
                } else {
                    i.saturating_sub(1)
                }],
            )
        } else if matches!(k, "ArrowUp" | "ArrowDown") {
            self.volume(num(p, "volume") + if k == "ArrowUp" { 5. } else { -5. });
            self.toast(lf!(
                "Volume  {}%",
                "音量  {}%",
                num(&self.lib.prefs, "volume")
            ))
        } else if !action(k).is_empty() {
            self.act(action(k), w, cx)
        }
    }
    pub fn wheel(&mut self, e: &gpui::ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let delta = f32::from(e.delta.pixel_delta(px(24.)).y);
        if delta == 0. {
            return;
        }
        let s = &mut self.ui;
        let pt = [e.position.x.into(), e.position.y.into()];
        if let Some(p) = s.popup.as_mut() {
            // rf-gpui splits a single wheel notch across several redraws.
            // Accumulate the actual distance, including precision touchpad input.
            let rows = match e.delta {
                gpui::ScrollDelta::Lines(d) => d.y / p.lines_per_notch,
                gpui::ScrollDelta::Pixels(_) => delta / 32.,
            };
            p.scroll_by(-rows);
            if inside(p.rect, pt) {
                let row = ((pt[1] - p.rect[1] - 6.) / 32.).floor();
                s.hover = if row >= 0. && row < p.rows() as f32 {
                    p.choices[p.offset + row as usize].0.clone()
                } else {
                    String::new()
                };
            }
        } else if !s.panel.is_empty() && inside(s.side, pt) {
            s.scroll = (s.scroll - delta).clamp(0., s.limit)
        } else if s.info && inside(s.card, pt) {
            s.info_scroll = (s.info_scroll - delta).clamp(0., s.info_limit)
        } else {
            self.volume(num(&self.lib.prefs, "volume") + 3. * delta.signum() as f64);
            self.toast(lf!(
                "Volume  {}%",
                "音量  {}%",
                num(&self.lib.prefs, "volume")
            ))
        }
        cx.notify()
    }
    fn drag(&mut self, hit: &Hit, pt: [f32; 2], w: &mut Window, cx: &mut Context<Self>) {
        let [x, y] = pt;
        let r = hit.rect;
        let t = ((x - r[0]) / r[2]).clamp(0., 1.);
        let parts: Vec<_> = hit.id.split(':').collect();
        match parts[0] {
            "seek" => self.ui.seek = Some(t as f64 * self.media.dur),
            "scroll" => {
                let f = ((y - r[1]) / r[3]).clamp(0., 1.);
                if parts[1] == "info" {
                    self.ui.info_scroll = f * self.ui.info_limit
                } else {
                    self.ui.scroll = f * self.ui.limit
                }
            }
            "sl" => {
                let k = parts[1];
                if k == "volume" {
                    self.volume(t as f64 * 200.)
                } else {
                    self.lib.prefs[k] = json!(if k == "size" {
                        (12. + t * 8.).round()
                    } else {
                        (100. * t).round()
                    });
                    if k != "size" && k != "cardTint" {
                        look::look(self.hwnd, &self.lib.prefs, w.is_maximized());
                        self.update_images(w, cx)
                    }
                    self.dirty = true
                }
            }
            "resize" => {
                let k = parts[1];
                let info = k == "info";
                let edge = parts[2];
                let s = &self.ui;
                let dims = &mut self.lib.prefs["panelSizes"][k];
                if edge != "y" {
                    let max = (s.w - 26.) * 0.76;
                    let width = if info { x - 13. } else { s.w - x - 13. };
                    dims["width"] = json!(
                        width
                            .clamp(if info { 246. } else { 298. }, max.max(298.))
                            .round()
                    )
                }
                if edge != "x" {
                    let y0 = if info { s.card[1] } else { s.side[1] };
                    dims[if info && s.more {
                        "moreHeight"
                    } else {
                        "height"
                    }] = json!(
                        (y - y0)
                            .clamp(if info { 124. } else { 214. }, (s.h - y0 - 100.).max(214.))
                            .round()
                    )
                }
                self.dirty = true
            }
            _ => {}
        }
        cx.notify()
    }
    pub fn down(&mut self, e: &MouseDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let pt = [e.position.x.into(), e.position.y.into()];
        self.ui.point = pt;
        let hit = self.ui.hit(pt);
        let id = hit.id.as_str();
        if self.ui.confirm.is_some() {
            if e.button == MouseButton::Left && matches!(id, "confirmYes" | "confirmNo") {
                self.act(id, w, cx)
            }
            return;
        }
        if !self.ui.edit.is_empty() {
            self.commit_edit(w)
        }
        if self.ui.mini.is_some() && matches!(id, "video" | "block" | "") {
            // The picture is the handle.
            if e.click_count == 2 {
                self.leave_mini();
                cx.notify()
            } else if e.button == MouseButton::Left {
                w.start_window_move()
            }
            return;
        }
        if e.button == MouseButton::Right {
            if self.ui.popup.take().is_some() {
                cx.notify();
                return;
            }
            if let Some(idx) = id.strip_prefix("file:") {
                self.act(&format!("menu:{idx}"), w, cx)
            } else if id == "video" {
                self.act("queue", w, cx)
            }
            return;
        }
        if id.starts_with("resize:") && e.click_count == 2 {
            let k = id.split(':').nth(1).unwrap();
            self.lib.prefs["panelSizes"]
                .as_object_mut()
                .unwrap()
                .remove(k);
            self.save("");
            cx.notify();
            return;
        }
        if id == "seek"
            || id.starts_with("sl:")
            || id.starts_with("resize:")
            || id.starts_with("scroll:")
        {
            self.drag(&hit, pt, w, cx);
            self.ui.drag = Some(hit);
            return;
        }
        if id == "video" {
            if self.media.loaded {
                self.act("play", w, cx);
                if e.click_count == 2 {
                    self.act("full", w, cx)
                }
            } else if e.click_count == 2 {
                self.act("open", w, cx)
            }
        } else if id == "move" && e.click_count == 2 {
            self.act("max", w, cx)
        } else {
            self.act(id, w, cx)
        }
    }
    pub fn up(&mut self, e: &MouseUpEvent, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(hit) = self.ui.drag.take() {
            self.drag(&hit, [e.position.x.into(), e.position.y.into()], w, cx);
            self.end_scrub(e.modifiers.shift);
            if self.dirty {
                self.save("")
            }
            cx.notify()
        }
    }
    pub fn end_scrub(&mut self, shift: bool) {
        if let Some(t) = self.ui.seek.take() {
            let dragging = std::mem::take(&mut self.media.scrubbing);
            let mode = field(&self.lib.prefs, "seekMode");
            let fast = if dragging {
                mode == "fast"
            } else {
                mode != "exact"
            };
            self.seek(t, fast != shift, 0.);
        }
    }
    pub fn motion(&mut self, e: &MouseMoveEvent, w: &mut Window, cx: &mut Context<Self>) {
        let pt = [e.position.x.into(), e.position.y.into()];
        self.ui.point = pt;
        self.ui.last_move = Some(Instant::now());
        if let Some(hit) = self.ui.drag.clone() {
            let previous = self.ui.seek;
            self.drag(&hit, pt, w, cx);
            if self.ui.seek != previous
                && let Some(t) = self.ui.seek
                && self.media.loaded
            {
                if !self.media.scrubbing {
                    self.media.scrubbing = true;
                    self.media.resume_after_scrub = !self.media.paused && !self.media.ended;
                    self.send(json!({"op":"scrubPause","value":true}));
                }
                // At most one in-flight decode plus the latest pointer target.
                self.seek(t, false, 0.);
            }
            return;
        }
        let s = &mut self.ui;
        let hot = s.hit(pt);
        if let Some(p) = &mut s.popup
            && p.cursor.take().is_some()
        {
            cx.notify()
        }
        let top = (s.full || s.borderless || self.lib.prefs["fixedTop"] != true)
            && pt[1] < if s.top { 51. } else { 19. };
        if top {
            s.top_since = Some(Instant::now())
        }
        if s.borderless || s.full && (pt[1] >= s.h - 14. || s.visible() && pt[1] > s.h - 90.) {
            s.wake = Some(Instant::now());
            cx.notify()
        }
        if s.top != top || s.hover != hot.id || hot.id == "seek" || hot.id == "block" {
            s.hover = hot.id;
            s.top = top;
            s.tip_since = (!hot.tip.is_empty()).then(Instant::now);
            s.tip_show = false;
            cx.notify()
        }
    }
}

fn jump_distance(k: &str, p: &Value) -> Option<f64> {
    let (ctrl, k) = k.strip_prefix("Ctrl+").map_or((false, k), |v| (true, v));
    let (field, sign) = match (ctrl, k.strip_prefix("Shift+").unwrap_or(k)) {
        (false, "ArrowLeft") => ("backward", -1.),
        (false, "ArrowRight") => ("forward", 1.),
        (true, "ArrowLeft") => ("ctrlBackward", -1.),
        (true, "ArrowRight") => ("ctrlForward", 1.),
        _ => return None,
    };
    Some(num(p, field).clamp(1., 600.) * sign)
}
#[test]
fn independent_jump_intervals() {
    let p = json!({"forward":7,"backward":3,"ctrlForward":37,"ctrlBackward":22});
    for (key, value) in [
        ("ArrowRight", 7.),
        ("ArrowLeft", -3.),
        ("Ctrl+ArrowRight", 37.),
        ("Ctrl+Shift+ArrowLeft", -22.),
    ] {
        assert_eq!(jump_distance(key, &p), Some(value))
    }
    assert_eq!(jump_distance("Alt+ArrowLeft", &p), None);
}
