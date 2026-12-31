use super::*;
type Lines = Vec<(&'static str, String)>;
fn pair(v: &Value, a: &str, b: &str) -> String {
    [field(v, a), field(v, b)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}
fn bytes(n: f64) -> String {
    if n > 1073741824. {
        format!("{:.2} GB", n / 1073741824.)
    } else if n > 0. {
        format!("{:.1} MB", n / 1048576.)
    } else {
        String::new()
    }
}
fn dims(v: &Value, w: &str, h: &str) -> String {
    if num(v, w) > 0. {
        format!("{} × {}", num(v, w), num(v, h))
    } else {
        String::new()
    }
}
impl Player {
    pub fn vfg_state(&self) -> String {
        let t = &self.media.tick;
        let selected = field(&self.lib.prefs, "interpolator");
        let rife = selected == "rife";
        let mv = selected == "mvtools";
        if !rife && !mv && self.sys.download.is_some() {
            return format!("Downloading · {}%", self.sys.percent);
        }
        if !rife && !mv && !self.sys.installed {
            return "Optional download · 179.1 MiB".into();
        }
        if self.lib.prefs["vfg"] != true {
            return if mv {
                "MVTools 29 · CPU"
            } else if rife {
                "RIFE 4.22 Lite · Vulkan"
            } else {
                "Installed · 8 / 10-bit YUV"
            }
            .into();
        }
        if !self.media.loaded {
            return "On · waiting for playback".into();
        }
        let rate = num(t, "vfgRate");
        let status = num(t, "vfgStatus");
        if rate == 1. {
            return if rife {
                "RIFE load protection · original frames first"
            } else {
                "4K speed protection · original frames first"
            }
            .into();
        }
        if t["vfgActive"] == true {
            let engine = if mv {
                "MVTools"
            } else if rife {
                "RIFE"
            } else {
                "VFG"
            };
            let mut msg = if rate > 0. && rate < status {
                format!("{engine} adaptive {rate}×")
            } else {
                format!("{engine} {status}×")
            };
            let drops = field(t, "frame-drop-count").parse::<u64>().unwrap_or(0);
            if drops > 0 && (mv || rife) {
                msg.push_str(&format!(" · dropped {drops}"))
            }
            return msg;
        }
        match status as i32 {
            -1 => "Skipped · source frame rate over limit",
            -2 => "Skipped · resolution over limit",
            -3 => "Unknown source frame rate",
            -4 => "Already near the target frame rate",
            _ => "Waiting for generated frames",
        }
        .into()
    }
    pub fn details(&self) -> (Lines, Lines) {
        let m = &self.media;
        let v = &m.info;
        let t = &m.tick;
        let fps = num(t, "estimated-vf-fps") * num(t, "speed");
        let mut a = vec![
            ("Source FPS", format!("{:.3} fps", num(v, "container-fps"))),
            (
                "Current FPS",
                if m.paused {
                    "Paused".into()
                } else if fps > 0. && t["seeking"] != "yes" {
                    format!("{fps:.3} fps")
                } else {
                    "Measuring…".into()
                },
            ),
        ];
        let mut filters = vec![];
        if t["vfgActive"] == true || t["vfgRate"] == 1. {
            filters.push(self.vfg_state())
        }
        let vf = field(v, "vf");
        if vf.contains("scaling-mode=nvidia") {
            filters.push("VSR".into())
        }
        if vf.contains("true-hdr=yes") && !player::native_hdr(field(v, "video-params/gamma")) {
            filters.push("RTX HDR".into())
        }
        a.extend([
            ("Enhancements", filters.join(" · ")),
            (
                "Display Output",
                pair(
                    v,
                    "video-target-params/primaries",
                    "video-target-params/gamma",
                ),
            ),
            (
                "Decoder",
                match field(v, "hwdec-current") {
                    "no" => "Software",
                    s => s,
                }
                .into(),
            ),
            ("Video Codec", field(v, "video-format").to_uppercase()),
            ("Dropped Frames", num(t, "frame-drop-count").to_string()),
            ("Duration", clock(m.dur)),
        ]);
        let mut extra = vec![
            ("Codec Details", field(v, "video-codec").to_string()),
            (
                "Pixel Format",
                field(v, "video-params/pixelformat").to_uppercase(),
            ),
            (
                "Output Size",
                dims(v, "video-out-params/w", "video-out-params/h"),
            ),
            ("Color Matrix", field(v, "video-params/colormatrix").into()),
            (
                "Dolby Vision",
                pair(v, "video-params/dovi-profile", "video-params/dolbyvision"),
            ),
            (
                "Audio",
                pair(v, "audio-codec-name", "audio-params/hr-channels"),
            ),
        ];
        for (k, label, divisor, unit) in [
            ("video-bitrate", "Video Bitrate", 1000., "kbps"),
            ("display-fps", "Display", 1., "Hz"),
            ("audio-params/samplerate", "Sample Rate", 1000., "kHz"),
        ] {
            let n = num(v, k);
            if n > 0. {
                extra.push((
                    label,
                    format!("{} {unit}", (n / divisor * 100.).round() / 100.),
                ))
            }
        }
        for (label, k) in [
            ("Renderer", "current-vo"),
            ("Container", "file-format"),
            ("Engine", "mpv-version"),
            ("FFmpeg", "ffmpeg-version"),
            ("Decoder Drops", "decoder-frame-drop-count"),
        ] {
            extra.push((label, field(v, k).into()))
        }
        a.retain(|(_, s)| !s.is_empty());
        extra.retain(|(_, s)| !s.is_empty());
        (a, extra)
    }
    fn surface(&self, b: &mut Paint, r: Rect, i: usize) {
        let p = &self.lib.prefs;
        b.zone(r, "block", "");
        let glass = p["glass"] == true;
        let sample = glass && self.samples[i].is_some() && self.media.loaded;
        if sample && let Some(img) = &self.images[i] {
            b.pic(r, img, 15., false)
        }
        let opacity = if !glass {
            255
        } else if i == 0 {
            (112. + num(p, "cardTint") * 1.42) as u32
        } else if sample {
            (144. + num(p, "tint") * 0.91) as u32
        } else {
            175
        };
        let base = if b.dark {
            if i == 0 { 0x0f1a18 } else { 0x191e1d }
        } else {
            0xf6fcfa
        };
        b.bg(r, alpha(base, opacity), 15.);
    }
    fn grips(&self, b: &mut Paint, [x, y, w, h]: Rect, info: bool) {
        let (k, edge, c) = if info {
            ("info", x + w, "b")
        } else {
            (self.ui.panel.as_str(), x, "r")
        };
        b.zone(
            [edge - 4., y + 7., 8., h - 14.],
            &format!("resize:{k}:x"),
            "Double-click to reset size",
        );
        if !info || !self.ui.folded {
            b.zone(
                [x + 7., y + h - 5., w - 14., 9.],
                &format!("resize:{k}:y"),
                "Double-click to reset size",
            );
            b.zone(
                [edge - 9., y + h - 10., 17., 16.],
                &format!("resize:{k}:{c}"),
                "Double-click to reset size",
            )
        }
    }
    pub fn card(&self, b: &mut Paint) -> f32 {
        let s = &self.ui;
        let m = &self.media;
        let v = &m.info;
        let [x, y, w, h] = s.card;
        self.surface(b, s.card, 0);
        let fs = b.fs;
        b.text(
            [x + 15., y + 2., w - 96., 43.],
            name(&m.path),
            fs + 1.,
            b.fg,
            -1,
            true,
        );
        b.zone([x + 15., y + 2., w - 96., 43.], "block", &m.path);
        b.btn(
            [x + w - 74., y + 9., 28., 28.],
            "fold",
            if s.folded { "⌄" } else { "⌃" },
            false,
        );
        b.tool(
            [x + w - 40., y + 8., 30., 30.],
            "info",
            "close",
            false,
            "Close  I",
        );
        self.grips(b, s.card, true);
        if s.folded {
            return 0.;
        }
        let mut pos = y + 46. - s.info_scroll;
        let line = fs + 12.;
        b.region([x + 10., y + 46., w - 20., h - 54.], |b| {
            let summary = [
                dims(v, "width", "height"),
                m.path.rsplit('.').next().unwrap_or("").to_uppercase(),
                bytes(num(v, "file-size")),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("  ·  ");
            b.text(
                [x + 15., pos, w - 30., line],
                summary,
                fs - 1.,
                b.fg,
                -1,
                true,
            );
            pos += line;
            b.text(
                [x + 15., pos, w - 98., line],
                pair(v, "video-params/primaries", "video-params/gamma"),
                fs - 1.,
                b.accent,
                -1,
                true,
            );
            let list = self.lib.list();
            if let Some(i) = list.iter().position(|p| *p == m.path) {
                b.text(
                    [x + w - 100., pos, 85., line],
                    format!("{} / {}", i + 1, list.len()),
                    fs - 1.,
                    b.accent,
                    1,
                    true,
                )
            }
            pos += line + 4.;
            b.bg([x + 15., pos, w - 30., 1.], b.hover, 0.);
            pos += 7.;
            let (main, extra) = self.details();
            for (j, lines) in [main, extra].into_iter().enumerate() {
                if j == 1 {
                    let r = [x + 15., pos + 3., w - 30., 31.];
                    b.text(
                        r,
                        if s.more {
                            "▾  Fewer Details"
                        } else {
                            "▸  More Details"
                        },
                        fs,
                        b.soft,
                        -1,
                        false,
                    );
                    b.zone(r, "more", "");
                    pos += 37.;
                    if !s.more {
                        break;
                    }
                }
                for (k, t) in lines {
                    let cw = fs * 7.8;
                    b.text([x + 15., pos, cw, line], k, fs - 1., b.soft, -1, false);
                    b.text(
                        [x + 15. + cw, pos, w - 30. - cw, line],
                        &t,
                        fs - 1.,
                        if k == "Current FPS" { b.accent } else { b.fg },
                        1,
                        true,
                    );
                    b.zone(
                        [x + 15., pos, w - 30., line],
                        "block",
                        if k == "Current FPS" {
                            "Estimated from filter output, including playback speed"
                        } else {
                            &t
                        },
                    );
                    pos += line;
                }
            }
            b.icon([x + 15., pos + 7., 19., 19.], "folder", true);
            b.text(
                [x + 42., pos, w - 60., 34.],
                "Show in Folder",
                fs - 1.,
                b.fg,
                -1,
                true,
            );
            b.zone([x + 15., pos, w - 30., 34.], "reveal", "");
            pos += 36.;
        });
        scrollbar(
            b,
            [x, y + 46., w, h - 54.],
            pos + s.info_scroll - y - 46.,
            s.info_scroll,
            "scroll:info",
        )
    }
    pub fn side(&self, b: &mut Paint) -> (f32, Option<String>) {
        let s = &self.ui;
        let [x, y, w, h] = s.side;
        let panel = s.panel.as_str();
        let l = x + 14.;
        let rw = w - 28.;
        self.surface(b, s.side, 1);
        let title = match panel {
            "settings" => "Settings",
            "history" => "History",
            "tracks" => "Audio & Subtitles",
            "folder" => match self.browser.mode.as_str() {
                "folder" => "Add Folder",
                "append" => "Add Videos",
                "sub" => "Load Subtitles",
                _ => "Open Video",
            },
            _ => "Playlist",
        };
        b.text(
            [l + 3., y + 1., rw - 50., 47.],
            title,
            b.fs + 2.,
            b.fg,
            -1,
            true,
        );
        if panel == "queue" {
            b.text(
                [l + 4. + (b.fs + 2.) * 4.6, y + 2., 100., 46.],
                self.lib.tab().items.len().to_string(),
                b.fs,
                b.soft,
                -1,
                true,
            )
        }
        if panel == "history" {
            b.btn(
                [x + w - 112., y + 11., 55., 27.],
                "clearHistory",
                "Clear",
                false,
            )
        }
        b.tool(
            [x + w - 44., y + 8., 32., 32.],
            "dismiss",
            "close",
            false,
            "Close  Esc",
        );
        let mut top = y + 50.;
        if panel == "settings" {
            let gap = rw / 5.;
            for (i, t) in ["Look", "Seek", "Enhance", "Speed", "System"]
                .iter()
                .enumerate()
            {
                b.btn(
                    [l + i as f32 * gap, top, gap - 3., 31.],
                    &format!("section:{i}"),
                    *t,
                    i == s.section,
                )
            }
            top += 41.;
        } else if panel == "queue" {
            let tab = self.lib.tab();
            let root = !tab.root.is_empty();
            let n = self.lib.tabs.len();
            let overflow = if n > 3 { 35. } else { 0. };
            let gap = ((rw - overflow) / (n.min(3) as f32)).min(146.);
            let start = (self.lib.sel + 1).saturating_sub(3);
            for (i, t) in self.lib.tabs.iter().enumerate().skip(start).take(3) {
                let selected = i == self.lib.sel;
                let tx = l + (i - start) as f32 * gap;
                let close = if selected && root { 26. } else { 0. };
                b.btn(
                    [tx, top, gap - 4. - close, 32.],
                    &format!("tab:{i}"),
                    if i == 0 { "Quick List" } else { name(&t.root) },
                    selected,
                );
                if close > 0. {
                    b.tool(
                        [tx + gap - 30., top + 3., 26., 26.],
                        "clear",
                        "close",
                        false,
                        "Remove this folder list",
                    )
                }
            }
            if n > 3 {
                b.tool(
                    [l + rw - 32., top, 32., 32.],
                    "allTabs",
                    "more",
                    false,
                    "All lists",
                )
            }
            top += 40.;
            let tree = self.lib.rows.iter().any(|r| matches!(r, Row::Folder(..)));
            let last = if tree {
                if tab.expanded.is_empty() {
                    "Expand All"
                } else {
                    "Collapse All"
                }
            } else if !root && !tab.items.is_empty() {
                "Clear"
            } else {
                ""
            };
            let gap = rw / if last.is_empty() { 3. } else { 4. };
            for (i, (id, t)) in [
                ("append", "Add Videos"),
                ("folder", "Add Folder"),
                ("toggle:thumbnails", "Thumbnails"),
                (if tree { "expand" } else { "clear" }, last),
            ]
            .into_iter()
            .enumerate()
            {
                if !t.is_empty() {
                    b.btn(
                        [l + gap * i as f32, top, gap - 3., 29.],
                        id,
                        t,
                        i == 2 && self.lib.prefs["thumbnails"] == true,
                    )
                }
            }
            top += 39.;
            if !self.browser.jobs.is_empty() {
                let total: usize = self
                    .browser
                    .jobs
                    .values()
                    .map(|j| j.progress.videos.load(Relaxed))
                    .sum();
                b.text(
                    [l, top, rw - 66., 28.],
                    format!("Scanning · videos found: {total}"),
                    b.fs - 1.,
                    b.accent,
                    -1,
                    false,
                );
                b.btn([l + rw - 62., top, 62., 28.], "cancelScan", "Cancel", false);
                top += 34.;
            }
        } else if panel == "folder" {
            let f = &self.browser;
            for (i, (id, t)) in [
                ("return", "Back"),
                ("drives", "This PC"),
                ("parent", "Up"),
                (
                    "choose",
                    if f.picker.is_some() {
                        "Cancel"
                    } else {
                        "System…"
                    },
                ),
            ]
            .into_iter()
            .enumerate()
            {
                b.btn(
                    [l + i as f32 * rw / 4., top, rw / 4. - 3., 29.],
                    id,
                    t,
                    false,
                )
            }
            top += 35.;
            let path = field(&f.dir, "path");
            b.btn(
                [l, top, rw - 64., 29.],
                "edit:path",
                if s.edit == "path" {
                    format!("{}│", s.input)
                } else if path.is_empty() {
                    "Paste a path, press Enter".into()
                } else {
                    path.to_string()
                },
                s.edit == "path",
            );
            b.btn([l + rw - 60., top, 60., 29.], "browse", "Browse", false);
            top += 34.;
            if f.selected.is_empty() && f.note.is_empty() && f.mode == "folder" && !path.is_empty()
            {
                b.btn(
                    [l, top, rw, 28.],
                    "addFolder",
                    "+  Add This Folder (with subfolders)",
                    true,
                )
            } else if !f.selected.is_empty() {
                b.btn(
                    [l, top, rw, 28.],
                    "chosen",
                    format!("Add Selected ({})", f.selected.len()),
                    true,
                )
            } else {
                b.text(
                    [l, top, rw, 28.],
                    if !f.note.is_empty() {
                        f.note.clone()
                    } else {
                        format!(
                            "Choose a file or folder   ·   {} items",
                            num(&f.dir, "count")
                        )
                    },
                    b.fs - 1.,
                    b.soft,
                    -1,
                    false,
                )
            }
            top += 33.;
        }
        let height = (y + h - 12. - top).max(1.);
        let mut pos = top - s.scroll;
        let mut request = None;
        b.bg([l, top - 4., rw, 1.], b.hover, 0.);
        b.region([x + 7., top, w - 14., height], |b| match panel {
            "settings" => pos = self.settings(b, l, pos, rw),
            "tracks" => {
                for (k, t, sel) in [("audio", "Audio", "aid"), ("sub", "Subtitles", "sid")] {
                    b.text([l, pos, rw, 39.], t, b.fs, b.accent, -1, true);
                    pos += 40.;
                    let v = &self.media.info;
                    let id = field(v, sel);
                    b.btn(
                        [l, pos, rw, 31.],
                        &format!("{k}:no"),
                        "Off",
                        id.is_empty() || id == "no",
                    );
                    pos += 37.;
                    for row in v["tracks"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|v| v["type"] == k)
                    {
                        let tid = field(row, "id");
                        let text = ["id", "lang", "title", "codec"]
                            .map(|key| field(row, key))
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join("  ·  ");
                        b.btn([l, pos, rw, 31.], &format!("{k}:{tid}"), text, id == tid);
                        pos += 37.;
                    }
                }
                b.btn(
                    [l, pos + 10., rw, 34.],
                    "subfile",
                    "+  Load Subtitle File",
                    true,
                );
                pos += 50.;
            }
            "folder" => {
                for k in ["videos", "items"] {
                    let dir = k == "items";
                    if !dir && self.browser.mode == "folder" {
                        continue;
                    }
                    for (i, v) in self.browser.dir[k]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .enumerate()
                    {
                        let f = v.as_str().unwrap_or("");
                        let r = [l, pos, rw, 36.];
                        pos += 37.;
                        if pos < top || r[1] > top + height {
                            continue;
                        }
                        let id = format!("{k}:{i}");
                        if b.hot == id {
                            b.bg(r, b.hover, 7.)
                        }
                        let offset = if (!dir && self.browser.mode != "sub")
                            || (dir
                                && self.browser.mode == "folder"
                                && !field(&self.browser.dir, "path").is_empty())
                        {
                            32.
                        } else {
                            0.
                        };
                        if offset > 0. {
                            let selected = self.browser.selected.iter().any(|s| s == f);
                            b.btn(
                                [l + 2., r[1] + 6., 24., 24.],
                                &format!("check:{i}"),
                                if selected { "✓" } else { "" },
                                selected,
                            )
                        }
                        b.icon(
                            [l + offset + 5., r[1] + 9., 18., 18.],
                            if dir {
                                "folder"
                            } else if self.browser.mode == "sub" {
                                "cc"
                            } else {
                                "play"
                            },
                            dir,
                        );
                        b.text(
                            [l + offset + 32., r[1], rw - 34. - offset, 36.],
                            name(f),
                            b.fs - 1.,
                            b.fg,
                            -1,
                            false,
                        );
                        b.zone([l + offset, r[1], rw - offset, 36.], &id, f);
                    }
                }
            }
            "history" => {
                if self.lib.history.is_empty() {
                    b.text(
                        [l, pos + 28., rw, 34.],
                        "Videos you play will appear here",
                        b.fs,
                        b.soft,
                        0,
                        false,
                    )
                }
                for (i, e) in self.lib.history.iter().enumerate() {
                    let y = pos;
                    pos += 65.;
                    if pos < top || y > top + height {
                        continue;
                    }
                    let id = format!("history:{i}");
                    let active = e.path == self.media.path;
                    if active || b.hot == id {
                        b.bg([l, y, rw, 61.], if active { b.active } else { b.hover }, 9.)
                    }
                    b.text(
                        [l + 9., y + 4., rw - 46., 27.],
                        name(&e.path),
                        b.fs,
                        if active { b.accent } else { b.fg },
                        -1,
                        true,
                    );
                    b.text(
                        [l + 9., y + 30., rw - 46., 23.],
                        format!(
                            "{}  /  {}",
                            if e.finished {
                                "Watched".into()
                            } else {
                                clock(e.pos)
                            },
                            clock(e.duration)
                        ),
                        b.fs - 2.,
                        b.soft,
                        -1,
                        false,
                    );
                    b.zone([l, y, rw - 32., 61.], &id, &e.path);
                    b.tool(
                        [l + rw - 30., y + 16., 28., 28.],
                        &format!("removeHistory:{i}"),
                        "close",
                        false,
                        "Remove from history",
                    )
                }
            }
            _ => {
                if self.lib.rows.is_empty() {
                    let cy = pos + (height * 0.39).max(24.);
                    b.icon([l + rw / 2. - 18., cy - 19., 36., 36.], "folder", true);
                    b.text(
                        [l, cy + 26., rw, 30.],
                        "Drop videos or folders here",
                        b.fs,
                        b.fg,
                        0,
                        true,
                    );
                    b.text(
                        [l, cy + 54., rw, 24.],
                        "Each folder gets its own tab, with collapsible subfolders",
                        b.fs.min(15.) - 2.,
                        b.soft,
                        0,
                        false,
                    );
                }
                let thumbs = self.lib.prefs["thumbnails"] == true;
                for (i, row) in self.lib.rows.iter().enumerate() {
                    let y = pos;
                    pos += row_height(row, b.fs);
                    if pos < top || y > top + height {
                        continue;
                    }
                    let h = pos - y - 3.;
                    let depth = match row {
                        Row::File(_, d) | Row::Folder(_, _, d, _) => *d,
                    };
                    let pad = depth.min(4) as f32 * 10.;
                    let x = l + pad;
                    let w = rw - pad;
                    let tab = self.lib.tab();
                    match row {
                        Row::Folder(k, label, _, count) => {
                            let expanded = tab.expanded.contains(k);
                            let id = format!("branch:{i}");
                            b.bg([x, y, w, h], if b.hot == id { b.rail } else { b.hover }, 7.);
                            b.text(
                                [x + 6., y, 15., h],
                                if expanded { "▾" } else { "▸" },
                                13.,
                                b.soft,
                                0,
                                false,
                            );
                            b.icon([x + 26., y + h / 2. - 9., 18., 18.], "folder", true);
                            b.text([x + 52., y, w - 183., h], label, b.fs, b.fg, -1, true);
                            let prefix = key(&tab.root) + k + "\\";
                            let tag = if expanded {
                                ""
                            } else if key(&self.media.path).starts_with(&prefix) {
                                "Current · "
                            } else if self
                                .lib
                                .history
                                .first()
                                .is_some_and(|e| key(&e.path).starts_with(&prefix))
                            {
                                "Last · "
                            } else {
                                ""
                            };
                            b.text(
                                [x + w - 133., y, 124., h],
                                format!("{tag}{count} video(s)"),
                                b.fs - 2.,
                                b.soft,
                                1,
                                false,
                            );
                            b.zone([x, y, w, h], &id, label)
                        }
                        Row::File(idx, _) => {
                            let f = &tab.items[*idx];
                            let active = self.media.path == *f;
                            let id = format!("file:{idx}");
                            if active || b.hot == id {
                                b.bg([x, y, w, h], if active { b.active } else { b.hover }, 9.)
                            }
                            let mut start = x + 7.;
                            let preview = self.cache.get(f);
                            if request.is_none()
                                && preview.is_none_or(|(v, _)| thumbs && v["thumbnail"] != true)
                            {
                                request = Some(f.clone())
                            }
                            let data = preview.map_or(&Value::Null, |(v, _)| v);
                            if thumbs {
                                let tw = if w > 330. { 80. } else { 55. };
                                let th = tw * 0.57;
                                let r = [start, y + (h - th) / 2., tw, th];
                                if let Some((_, Some(pic))) = preview {
                                    b.pic(r, pic, 6., true)
                                } else {
                                    b.bg(r, b.hover, 6.);
                                    b.icon(
                                        [start + tw / 2. - 10., y + h / 2. - 10., 20., 20.],
                                        "play",
                                        false,
                                    )
                                }
                                start += tw + 10.;
                            }
                            let e = self.lib.history.iter().find(|e| e.path == *f);
                            let last =
                                !active && self.lib.history.first().is_some_and(|e| e.path == *f);
                            let space = x + w - start - 30.;
                            let color = if active { b.accent } else { b.fg };
                            let duration = e.map_or(num(data, "duration"), |v| v.duration);
                            let len = if duration >= 3600. { 66. } else { 50. };
                            b.text(
                                [start, y + 6., space - len, 25.],
                                format!("{}{}", if last { "Last  " } else { "" }, name(f)),
                                b.fs,
                                color,
                                -1,
                                true,
                            );
                            b.text(
                                [start + space - len, y + 6., len, 25.],
                                if duration > 0. {
                                    clock(duration)
                                } else {
                                    "—".into()
                                },
                                b.fs - 2.,
                                color,
                                1,
                                true,
                            );
                            let codec = if field(data, "codec").is_empty() {
                                f.rsplit('.').next().unwrap_or("")
                            } else {
                                field(data, "codec")
                            }
                            .to_uppercase();
                            let meta = [
                                codec,
                                dims(data, "width", "height"),
                                if num(data, "fps") > 0. {
                                    format!("{:.2} fps", num(data, "fps"))
                                } else {
                                    String::new()
                                },
                            ]
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<_>>()
                            .join(" · ");
                            let aux = if space >= 210. { 70. } else { 0. };
                            b.text(
                                [start, y + 31., space - aux, 22.],
                                meta,
                                b.fs - 2.,
                                b.soft,
                                -1,
                                false,
                            );
                            if aux > 0. {
                                b.text(
                                    [start + space - aux, y + 31., aux, 22.],
                                    bytes(num(data, "bytes")),
                                    b.fs - 2.,
                                    b.soft,
                                    1,
                                    false,
                                )
                            }
                            if let Some(e) = e {
                                let pct = if e.finished {
                                    1.
                                } else {
                                    (e.pos / e.duration.max(0.1)).clamp(0., 1.) as f32
                                };
                                b.bg([start, y + h - 5., space, 2.], b.hover, 1.);
                                b.bg(
                                    [start, y + h - 5., space * pct, 2.],
                                    alpha(b.accent, 150),
                                    1.,
                                )
                            }
                            b.zone([x, y, w - 27., h], &id, f);
                            b.tool(
                                [x + w - 27., y + h / 2. - 14., 27., 28.],
                                &format!("menu:{idx}"),
                                "more",
                                false,
                                "More · right-click",
                            )
                        }
                    }
                }
            }
        });
        let limit = scrollbar(
            b,
            [x, top, w, height],
            pos + s.scroll - top,
            s.scroll,
            "scroll:side",
        );
        self.grips(b, s.side, false);
        (limit, request)
    }
}
pub fn row_height(r: &Row, fs: f32) -> f32 {
    match r {
        Row::File(..) => 66. + (fs - 14.).max(0.) * 2.,
        _ => 40.,
    }
}
fn scrollbar(b: &mut Paint, [x, y, w, h]: Rect, total: f32, scroll: f32, id: &str) -> f32 {
    let limit = (total - h).max(0.);
    if limit > 0. {
        let height = (h * h / total).max(18.).min(h);
        b.bg(
            [
                x + w - 7.,
                y + (h - height) * scroll.min(limit) / limit,
                3.5,
                height,
            ],
            b.rail,
            2.,
        );
        b.zone([x + w - 12., y, 9., h], id, "")
    }
    limit
}
