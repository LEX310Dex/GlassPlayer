use super::*;
impl Player {
    pub fn send(&self, v: Value) {
        let _ = self.tx.send(v);
    }
    pub fn log(&mut self, v: Value) {
        if let Some(f) = &mut self.log {
            let _ = writeln!(
                f,
                "{}",
                json!({"ms":self.start.elapsed().as_millis(),"data":v})
            );
        }
    }
    pub fn toast(&mut self, text: impl Into<String>) {
        self.ui.note = Some((text.into(), Instant::now()))
    }
    pub fn config(&self) {
        let mut p = self.lib.prefs.clone();
        p["displayHz"] = json!(placement::hz(self.hwnd));
        self.send(json!({"op":"config","value":p}))
    }
    pub fn check_updates(&mut self) {
        if !self.sys.checking {
            self.sys.checking = true;
            update::check(Proxy(self.push.clone()))
        }
    }
    pub fn close(&mut self) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.browser.picker = None;
        self.browser.jobs.clear();
        look::cloak(self.hwnd, true);
        if let Some(d) = &self.sys.download {
            d.cancel()
        }
        self.save("");
        self.log(json!({"event":"finish","glass":look::status(self.hwnd),"sequence":rf_glass::present_seq(self.hwnd)}));
        self.send(json!({"op":"quit"}));
    }
    fn remember(&mut self) {
        let m = &self.media;
        if m.loaded
            && let Some(h) = self
                .lib
                .history
                .iter_mut()
                .find(|h| h.path == m.path && h.opened == m.opened)
        {
            h.pos = if m.ended { 0. } else { m.pos };
            h.duration = m.dur;
            h.finished = m.ended;
        }
    }
    pub fn save(&mut self, edited: &str) {
        self.remember();
        if !self.ui.full && self.lib.primary {
            placement::capture(self.hwnd, &mut self.lib.state["window"])
        }
        if let Err(e) = self.lib.commit(edited) {
            self.toast(format!("Could not save settings · {e}"))
        }
        self.saved = Instant::now();
        self.dirty = false
    }
    pub fn play(&mut self, file: String, start: Option<f64>, paused: bool, w: &mut Window) {
        if file.is_empty() {
            return;
        }
        self.remember();
        self.ui.seek = None;
        self.ui.drag = None;
        let old = self.lib.history.iter().find(|h| key(&h.path) == key(&file));
        let dur = old.map_or(0., |h| h.duration);
        let pos = start.unwrap_or_else(|| {
            old.filter(|h| {
                self.lib.prefs["resume"] == true && h.pos >= 2. && h.pos < h.duration - 2.
            })
            .map_or(0., |h| h.pos)
        });
        self.lib.playing = self.lib.locate(&file);
        if let Some(i) = self.lib.playing {
            self.lib.tabs[i].reveal(&file);
            if i == self.lib.sel {
                self.lib.refresh();
                self.ui.reveal = true
            }
        }
        self.media = Media {
            path: file.clone(),
            pos,
            dur,
            paused,
            ..Default::default()
        };
        self.samples = Default::default();
        self.ui.info_scroll = 0.;
        self.ui.note = None;
        w.set_window_title(&format!("{} · GlassPlayer 1.1.0", name(&file)));
        self.send(json!({"op":"play","value":file,"start":pos,"paused":paused}));
        if start.is_none() && pos > 0. {
            self.toast(format!("Resuming from {}", clock(pos)))
        }
    }
    pub fn stop(&mut self, w: &mut Window) {
        self.remember();
        self.send(json!({"op":"stop"}));
        self.media = Media::default();
        self.ui.info = false;
        self.samples = Default::default();
        if self.ui.full {
            w.toggle_fullscreen()
        }
        w.set_window_title("GlassPlayer 1.1.0");
        self.save("")
    }
    pub fn skip(&mut self, d: isize, auto: bool, w: &mut Window) {
        let list = self.lib.list();
        let n = list.len();
        if n == 0 {
            return;
        }
        let mode = self.lib.prefs["mode"].as_u64().unwrap_or_default();
        let i = list.iter().position(|p| *p == self.media.path);
        let next = if let Some(i) = i {
            if auto && mode == 0 && i + 1 == n {
                return;
            }
            if auto && mode == 2 {
                i
            } else if mode == 3 && n > 1 {
                (i + 1 + now() as usize % (n - 1)) % n
            } else {
                (i as isize + d).rem_euclid(n as isize) as usize
            }
        } else if auto {
            return;
        } else if d < 0 {
            n - 1
        } else {
            0
        };
        self.play(list[next].clone(), auto.then_some(0.), false, w)
    }
    pub fn seek(&mut self, t: f64, fast: bool, delta: f64) {
        let auto = self.lib.prefs["seekMode"] == "auto";
        let m = &mut self.media;
        if !m.loaded || m.dur <= 0. {
            return;
        }
        let end = (m.dur - 0.05).max(0.);
        m.pos = t.clamp(0., end);
        m.ended = false;
        if m.waiting.is_some() {
            m.queued = Some((m.pos, fast));
            return;
        }
        m.refine = fast && auto && delta == 0.;
        let rel = delta != 0. && m.pos > 0. && m.pos < end;
        self.ticket += 1;
        m.waiting = Some((self.ticket, Instant::now()));
        let value = if rel { delta } else { m.pos };
        let preview = m.scrubbing;
        let resume = !preview && std::mem::take(&mut m.resume_after_scrub);
        self.send(json!({"op":if rel{"jump"}else{"seek"},"value":value,"ticket":self.ticket,"mode":if fast{"fast"}else{"exact"},"preview":preview}));
        if resume {
            self.send(json!({"op":"scrubPause","value":false}));
        }
    }
    fn seek_done(&mut self) {
        self.media.waiting = None;
        if let Some((t, fast)) = self.media.queued.take() {
            self.seek(t, fast, 0.)
        }
    }
    fn import(&mut self, result: Import, w: &mut Window) {
        self.ui.confirm = None;
        let Import {
            groups,
            subs,
            append,
            skipped,
        } = result;
        self.ui.popup = None;
        let mut first = None;
        let mut count = 0;
        let mut group = false;
        for (root, paths) in groups {
            if paths.is_empty() {
                continue;
            }
            let idx = if !root.is_empty() {
                group = true;
                self.lib
                    .tabs
                    .iter()
                    .position(|t| key(&t.root) == key(&root))
                    .unwrap_or_else(|| {
                        self.lib.tabs.push(Tab {
                            root: root.clone(),
                            ..Default::default()
                        });
                        self.lib.tabs.len() - 1
                    })
            } else if append {
                self.lib.sel
            } else {
                let idx = self
                    .lib
                    .tabs
                    .iter()
                    .position(|t| {
                        (!self.lib.primary || !t.root.is_empty())
                            && paths.iter().all(|s| t.items.contains(s))
                    })
                    .unwrap_or(0);
                if idx == 0 && self.lib.primary {
                    self.lib.tabs[0].items.clear()
                }
                idx
            };
            let tab = &mut self.lib.tabs[idx];
            let before = tab.items.len();
            let target = paths[0].clone();
            if !root.is_empty() && before == 0 {
                tab.items = paths;
            } else if !root.is_empty() {
                // Reimported folders normally contain every previous entry.
                // Adopt the worker's sorted sequence without a second UI-thread sort.
                let keys = paths
                    .iter()
                    .map(|s| key(s))
                    .collect::<std::collections::HashSet<_>>();
                if tab.items.iter().all(|s| keys.contains(&key(s))) {
                    tab.items = paths;
                } else {
                    tab.add(paths);
                }
            } else {
                tab.add(paths);
            }
            count += tab.items.len().saturating_sub(before);
            let file = if root.is_empty() {
                tab.items
                    .iter()
                    .find(|s| key(s) == key(&target))
                    .cloned()
                    .unwrap_or(target)
            } else {
                tab.items[0].clone()
            };
            if before == 0 {
                tab.reveal(&file)
            }
            if first.is_none() {
                first = Some((idx, file))
            }
        }
        if let Some((i, file)) = first {
            self.lib.select(i);
            self.ui.scroll = 0.;
            if group || append {
                self.panel("queue")
            } else if matches!(self.ui.panel.as_str(), "history" | "folder") {
                self.panel("")
            }
            if !append || self.media.path.is_empty() {
                self.play(file, None, false, w)
            } else {
                self.toast(format!("Videos added: {count}"))
            }
            self.save("")
        } else if subs.is_empty() {
            self.toast("No playable videos found")
        }
        if skipped > 0 {
            self.toast(format!(
                "Videos added: {count}. Unreadable items skipped: {skipped}"
            ));
        }
        for s in subs {
            if self.media.path.is_empty() {
                self.toast("Open a video first");
                continue;
            }
            if !self.media.subtitles.contains(&s) {
                if self.media.loaded {
                    self.send(json!({"op":"subfile","value":s}))
                }
                self.media.subtitles.push(s)
            }
        }
    }
    fn tick(&mut self, v: Value, w: &mut Window) -> bool {
        if !self.media.loaded {
            return false;
        }
        if (self.ui.info || self.log.is_some()) && self.last_info.elapsed().as_secs_f32() > 1.5 {
            self.send(json!({"op":"info"}));
            self.last_info = Instant::now()
        }
        let m = &mut self.media;
        if m.waiting.is_some() || m.scrubbing {
            return false;
        }
        if m.tick == v && m.paused {
            return false;
        }
        if !field(&v, "time-pos").is_empty() {
            m.pos = num(&v, "time-pos")
        }
        if num(&v, "duration") > 0. {
            m.dur = num(&v, "duration")
        }
        m.paused = v["pause"] == "yes";
        let end = v["eof-reached"] == "yes";
        let advance = end && !m.ended;
        m.ended = end;
        m.tick = v;
        self.dirty = true;
        self.remember();
        if advance {
            self.save("");
            self.skip(1, true, w)
        }
        !self.ui.full || self.ui.visible() || self.ui.info
    }
    fn clock_event(&mut self) -> bool {
        let mut redraw = self.poll_files();
        // Remember a move/resize even when paused, or when the next operation
        // is maximizing. Never record temporary fullscreen or minimized bounds.
        if self.lib.primary && !self.ui.full && !self.closing {
            let mut next = self.lib.state["window"].clone();
            placement::capture(self.hwnd, &mut next);
            if next != self.lib.state["window"] {
                self.lib.state["window"] = next;
                self.dirty = true;
            }
        }
        if self.ui.full
            && !self.ui.visible()
            && self
                .ui
                .last_move
                .is_some_and(|t| t.elapsed().as_millis() > 1200)
        {
            unsafe {
                if GetForegroundWindow() == self.hwnd as _ {
                    SetCursor(std::ptr::null_mut());
                }
            }
            self.ui.last_move = None;
        }
        let state = match rf_glass::state(self.hwnd) {
            rf_glass::GlassState::Starting => 1,
            rf_glass::GlassState::Running => 2,
            rf_glass::GlassState::Off => 0,
            _ => 3,
        };
        if self.ui.glass_state != state {
            self.ui.glass_state = state;
            redraw = true
        }
        if self.dirty && self.saved.elapsed().as_secs_f32() > 2.5 && self.ui.drag.is_none() {
            self.save("")
        }
        if self
            .media
            .waiting
            .is_some_and(|(_, t)| t.elapsed().as_secs_f32() > 2.5)
        {
            self.seek_done();
            redraw = true
        }
        if self
            .ui
            .note
            .as_ref()
            .is_some_and(|(_, t)| t.elapsed().as_secs_f32() > 2.6)
        {
            self.ui.note = None;
            redraw = true
        }
        if self.ui.borderless
            && self.ui.drag.is_none()
            && self.ui.popup.is_none()
            && (self.ui.wake.is_some() || self.ui.top)
        {
            let outside = unsafe {
                let mut pt = Default::default();
                let mut r = Default::default();
                GetCursorPos(&mut pt) != 0
                    && GetWindowRect(self.hwnd as _, &mut r) != 0
                    && (pt.x < r.left || pt.x >= r.right || pt.y < r.top || pt.y >= r.bottom)
            };
            if outside || self.ui.wake.is_none_or(|t| t.elapsed().as_secs_f32() > 2.) {
                self.ui.wake = None;
                self.ui.top = false;
                self.ui.tip_show = false;
                self.ui.tip_since = None;
                self.ui.hover.clear();
                redraw = true;
            }
        }
        if self.ui.wake.is_some_and(|t| t.elapsed().as_secs_f32() > 2.)
            && self.ui.panel.is_empty()
            && self.ui.popup.is_none()
            && self.ui.drag.is_none()
        {
            self.ui.wake = None;
            redraw = true
        }
        if !self.ui.tip_show
            && self
                .ui
                .tip_since
                .is_some_and(|t| t.elapsed().as_millis() > 560)
        {
            self.ui.tip_show = true;
            redraw = true
        }
        if self.ui.top
            && self
                .ui
                .top_since
                .is_some_and(|t| t.elapsed().as_secs_f32() > 1.2)
        {
            unsafe {
                let mut pt = Default::default();
                GetCursorPos(&mut pt);
                windows_sys::Win32::Graphics::Gdi::ScreenToClient(self.hwnd as _, &mut pt);
                if pt.y < 0
                    || pt.y as f32 > self.ui.dpi * 52.
                    || pt.x < 0
                    || pt.x as f32 > self.ui.w * self.ui.dpi
                {
                    self.ui.top = false;
                    redraw = true
                }
            }
        }
        redraw
    }
    pub fn receive(&mut self, msg: Msg, w: &mut Window, cx: &mut Context<Self>) {
        match msg {
            Msg::Closed => {
                if !self.closing && !self.sys.warning.is_empty() {
                    rfd::MessageDialog::new()
                        .set_title("GlassPlayer")
                        .set_description(&self.sys.warning)
                        .set_level(rfd::MessageLevel::Error)
                        .show();
                }
                rf_glass::detach(self.hwnd);
                w.remove_window();
                cx.quit();
                return;
            }
            _ if self.closing => return,
            Msg::Clock => {
                if !self.clock_event() {
                    return;
                }
            }
            Msg::Open(paths) => {
                unsafe {
                    if IsIconic(self.hwnd as _) != 0 {
                        ShowWindow(self.hwnd as _, SW_RESTORE);
                    }
                }
                w.activate_window();
                if !paths.is_empty() {
                    self.scan(paths, false)
                }
            }
            Msg::Scanned(id, result) => {
                if self.browser.jobs.remove(&id).is_none() {
                    return;
                }
                match result {
                    Ok(import) => {
                        if self.log.is_some() {
                            self.log(json!({"event":"import","count":import.groups.iter().map(|g|g.1.len()).sum::<usize>(),"skipped":import.skipped}))
                        }
                        self.import(import, w)
                    }
                    Err(e) => self.toast(format!("Import failed · {e}")),
                }
            }
            Msg::Chosen(id, files) => {
                if self.browser.picker.as_ref().map(|p| p.id) != Some(id) {
                    return;
                }
                self.browser.picker = None;
                if self.log.is_some() {
                    self.log(json!({"event":"picker","error":files.as_ref().err().map(|e|format!("{e:#}"))}))
                }
                if self.ui.panel == "folder" {
                    match files {
                        Ok(files) => self.picked(files),
                        Err(e) => self.toast(format!("System picker failed · {e}")),
                    }
                }
            }
            Msg::Browsed(id, data) => {
                if self.ui.panel != "folder" || self.browser.request != id {
                    return;
                }
                self.browser.reading = None;
                self.browser.note.clear();
                match data {
                    Ok(data) if data.is_string() => {
                        self.picked(vec![data.as_str().unwrap().into()])
                    }
                    Ok(data) => {
                        self.browser.dir = data;
                        self.browser.selected.clear();
                        self.ui.scroll = 0.;
                    }
                    Err(e) => self.browser.note = format!("Could not read · {e}"),
                }
                if self.log.is_some() {
                    self.log(json!({"event":"directories","error":self.browser.note,"count":self.browser.dir["count"]}))
                }
            }
            Msg::Backdrop(samples) => {
                self.samples = samples;
                self.update_images(w, cx)
            }
            Msg::Send(v) => {
                if self.log.is_some() && v["event"] != "preview" {
                    self.log(v.clone())
                }
                match field(&v, "event") {
                    "preview" => {
                        self.busy = false;
                        let path = field(&v, "path").to_string();
                        let mut meta = v;
                        let pic = preview_image(&meta);
                        meta["pixels"] = Value::Null;
                        self.lru.retain(|p| p != &path);
                        self.lru.push_back(path.clone());
                        if let Some((_, Some(old))) = self.cache.insert(path, (meta, pic)) {
                            cx.drop_image(old, Some(w))
                        }
                        if self.lru.len() > 150
                            && let Some(old) = self.lru.pop_front()
                            && let Some((_, Some(pic))) = self.cache.remove(&old)
                        {
                            cx.drop_image(pic, Some(w))
                        }
                    }
                    "loaded" => {
                        let m = &mut self.media;
                        if key(field(&v, "path")) != key(&m.path) {
                            return;
                        }
                        m.loaded = true;
                        m.opened = now();
                        self.lib.history.retain(|h| key(&h.path) != key(&m.path));
                        self.lib.history.insert(
                            0,
                            Seen {
                                path: m.path.clone(),
                                opened: m.opened,
                                pos: m.pos,
                                duration: m.dur,
                                finished: false,
                            },
                        );
                        let tracks = std::mem::take(&mut m.restore_tracks);
                        for s in &self.media.subtitles {
                            self.send(json!({"op":"subfile","value":s}))
                        }
                        for (op, value) in tracks {
                            self.send(json!({"op":op,"value":value}))
                        }
                        self.save("");
                    }
                    "seekReady" => {
                        if v["ticket"] == self.ticket && self.media.waiting.is_some() {
                            // A keyframe may be many seconds away on long-GOP streams. Refine only
                            // the last seek, only in auto mode, and never recurse on exact completion.
                            if self.media.refine
                                && self.media.queued.is_none()
                                && let Ok(actual) = field(&v, "pos").parse::<f64>()
                                && (self.media.pos - actual).abs() > 1.5
                            {
                                self.media.queued = Some((self.media.pos, false))
                            }
                            self.seek_done()
                        }
                    }
                    "tick" => {
                        if !self.tick(v, w) {
                            return;
                        }
                    }
                    "info" => {
                        if self.media.loaded
                            && key(field(&v["data"], "path")) == key(&self.media.path)
                        {
                            self.media.info = v["data"].clone()
                        }
                    }
                    "update" => {
                        self.sys.checking = false;
                        self.sys.status = field(&v, "text").into();
                        self.sys.newer = v["newer"] == true;
                        if self.sys.newer {
                            self.toast(self.sys.status.clone())
                        }
                    }
                    "vfgProgress" => {
                        self.sys.percent =
                            (100. * num(&v, "done") / num(&v, "total").max(1.)) as u64
                    }
                    "vfgDone" => {
                        self.sys.download = None;
                        self.sys.installed = v["ok"] == true;
                        if self.sys.installed && self.lib.prefs["interpolator"] == "vfg" {
                            self.change("vfg", json!(true), w);
                            self.toast("VFG installed and enabled")
                        } else if self.sys.installed {
                            self.toast("VFG installed")
                        } else {
                            self.toast(field(&v, "text"))
                        }
                    }
                    "warning" | "fatal" | "error" | "vfgFailed" => {
                        let text = field(&v, "text").to_owned();
                        if v["op"] == "play" {
                            self.stop(w)
                        }
                        if matches!(field(&v, "op"), "jump" | "seek") {
                            self.seek_done()
                        }
                        if (v["op"] == "config" || v["event"] == "vfgFailed")
                            && self.lib.prefs["vfg"] == true
                        {
                            self.change("vfg", json!(false), w);
                            self.toast(if self.lib.prefs["interpolator"] == "mvtools" {
                                "MVTools failed to start. Back to normal playback"
                            } else if self.lib.prefs["interpolator"] == "rife" {
                                "RIFE failed to start. Back to normal playback"
                            } else {
                                "VFG failed to start. Back to normal playback"
                            })
                        } else if self.sys.warning != text {
                            self.toast(&text)
                        }
                        self.sys.warning = text;
                    }
                    _ => {}
                }
            }
        }
        cx.notify()
    }
}
