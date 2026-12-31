use super::*;
pub fn choices(k: &str, engine: &str) -> Vec<(Value, String)> {
    let items: &[(&str, &str)] = match k {
        "interpolator" => {
            if vfg::preferred() == "vfg" {
                &[
                    ("vfg", "NVIDIA VFG · Best"),
                    ("rife", "RIFE · Beta"),
                    ("mvtools", "CPU · MVTools"),
                ]
            } else {
                &[
                    ("rife", "RIFE · Beta"),
                    ("mvtools", "CPU · MVTools"),
                    ("vfg", "NVIDIA VFG"),
                ]
            }
        }
        "startupPanel" => &[("queue", "Playlist"), ("history", "History")],
        "fixedTop" => &[("false", "Auto-hide"), ("true", "Always Shown")],
        "externalOpen" => &[("new", "New Window"), ("current", "Current Window")],
        "hw" => &[
            ("auto", "Auto · D3D11 First"),
            ("copy", "D3D11 Copy-Back"),
            ("no", "Software"),
        ],
        "hdr" => &[
            ("auto", "Match Display"),
            ("native", "Native HDR Output"),
            ("sdr", "Tone Map to SDR"),
        ],
        "seekMode" => &[
            ("auto", "Fast Bar · Exact Keys"),
            ("fast", "Fast · Keyframes"),
            ("exact", "Exact · Set Time"),
        ],
        "rifeQuality" | "mvtoolsQuality" => &[
            ("960", "Performance · 960 px"),
            ("1280", "Balanced · 1280 px"),
            ("1920", "High · 1920 px"),
        ],
        "fpsLimit" => &[
            ("-1", "≤ Half Refresh Rate"),
            ("24", "≤ 24 fps"),
            ("30", "≤ 30 fps"),
            ("60", "≤ 60 fps"),
            ("0", "No Limit"),
        ],
        "resLimit" => &[
            ("720", "≤ 720p"),
            ("1080", "≤ 1080p"),
            ("1440", "≤ 1440p"),
            ("2160", "≤ 4K"),
            ("0", "No Limit"),
        ],
        "multiple" => &[
            ("0", "Auto · Refresh Rate"),
            ("-1", "Auto · Half Refresh"),
            ("2", "2×"),
            ("3", "3×"),
            ("4", "4×"),
            ("5", "5×"),
            ("6", "6×"),
            ("7", "7×"),
            ("8", "8×"),
        ],
        _ => &[],
    };
    items
        .iter()
        .filter(|(v, _)| {
            k != "multiple" || v.parse::<i64>().is_ok_and(|n| n <= vfg::max_factor(engine))
        })
        .map(|(v, t)| (serde_json::from_str(v).unwrap_or(json!(v)), t.to_string()))
        .collect()
}
impl Player {
    pub fn rates(&self) -> Vec<f64> {
        let p = &self.lib.prefs;
        let mut v = vec![
            0.25,
            0.5,
            0.75,
            1.,
            1.1,
            1.25,
            1.5,
            1.75,
            2.,
            2.5,
            3.,
            4.,
            num(p, "fast"),
            num(p, "speed"),
        ];
        for r in p["presets"].as_array().into_iter().flatten() {
            v.push(num(r, "speed"))
        }
        v.retain(|s| (0.25..=4.).contains(s));
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    }
    pub fn settings(&self, b: &mut Paint, x: f32, mut y: f32, w: f32) -> f32 {
        let p = &self.lib.prefs;
        let s = &self.ui;
        let sys = &self.sys;
        let fs = b.fs;
        let row = fs + 25.;
        let mut draw = |kind: &str, label: &str, k: &str| {
            let size = if kind == "title" { 40. } else { row };
            let ctrl = (w * 0.54).min(213.);
            let dx = x + w - ctrl;
            if kind == "engineGuide" {
                let font = fs - 1.;
                let col = font * 5.7;
                let h = font + 9.;
                let narrow = w - col < 21. * font;
                for (id, name, first, second) in [
                    ("vfg", "VFG", "NVIDIA RTX", "40 / 50 series preferred"),
                    ("rife", "RIFE", "Vulkan GPU", "RTX 20/30, RX, Arc"),
                    (
                        "mvtools",
                        "MVTools",
                        "Integrated or busy GPU",
                        "6+ CPU cores",
                    ),
                ] {
                    let selected = p["interpolator"] == id;
                    b.text(
                        [x, y, col, h],
                        name,
                        font,
                        if selected { b.accent } else { b.fg },
                        -1,
                        true,
                    );
                    let separator = if narrow {
                        "\n"
                    } else if id == "vfg" {
                        " "
                    } else {
                        ", "
                    };
                    for line in format!("{first}{separator}{second}").lines() {
                        b.text([x + col, y, w - col, h], line, font, b.soft, -1, false);
                        y += h;
                    }
                }
                y += 5.;
                return;
            }
            if kind == "note" {
                let max = (w / ((fs - 1.) * 0.48)) as usize;
                for line in note_lines(label, max.max(1)) {
                    b.text([x, y, w, fs + 7.], line, fs - 1., b.soft, -1, false);
                    y += fs + 7.;
                }
                y += 6.;
                return;
            }
            if !matches!(kind, "button" | "preset" | "title") {
                let width = if kind == "toggle" {
                    w - 45.
                } else {
                    w - ctrl - 3.
                };
                b.text([x, y, width, size], label, fs, b.fg, -1, false)
            }
            match kind {
                "title" => b.text([x, y, w, size], label, fs, b.accent, -1, true),
                "toggle" => {
                    let enabled = match k {
                        "thumb" => sys.thumb,
                        "menu" => sys.menu,
                        _ => p[k] == true,
                    };
                    b.bg(
                        [x + w - 38., y + size / 2. - 10., 38., 20.],
                        if enabled {
                            alpha(b.accent, 255)
                        } else {
                            b.rail
                        },
                        10.,
                    );
                    b.bg(
                        [
                            x + w - if enabled { 18. } else { 36. },
                            y + size / 2. - 8.,
                            16.,
                            16.,
                        ],
                        if b.dark && enabled {
                            0x102b22ff
                        } else {
                            0xffffffff
                        },
                        8.,
                    );
                    b.zone([x, y, w, size], &format!("toggle:{k}"), label);
                }
                "slider" => {
                    let value = num(p, k) as f32;
                    b.slider(
                        [dx, y, ctrl - 40., size],
                        &format!("sl:{k}"),
                        if k == "size" {
                            (value - 12.) / 8.
                        } else {
                            value / 100.
                        },
                    );
                    b.text(
                        [x + w - 35., y, 35., size],
                        value.to_string(),
                        fs - 1.,
                        b.soft,
                        1,
                        true,
                    );
                }
                "button" => b.btn([x, y + 4., w, size - 8.], k, label, false),
                "bind" | "edit" | "choice" => {
                    let id = if kind == "choice" { "pick" } else { kind };
                    let active = s.binding == k || s.edit == k;
                    let t = if s.binding == k {
                        "Press a key…".into()
                    } else if s.edit == k {
                        format!("{}│", s.input)
                    } else if k == "fast" {
                        format!("{}×", num(p, k))
                    } else {
                        choices(k, field(p, "interpolator"))
                            .into_iter()
                            .find(|(v, _)| *v == p[k])
                            .map(|(_, label)| label)
                            .unwrap_or_else(|| {
                                p[k].as_str()
                                    .map(str::to_string)
                                    .unwrap_or_else(|| p[k].to_string())
                            })
                    };
                    b.btn(
                        [dx, y + 4., ctrl, size - 8.],
                        &format!("{id}:{k}"),
                        if kind == "choice" {
                            format!("{t}   ▾")
                        } else {
                            t
                        },
                        active,
                    );
                }
                "preset" => {
                    let entry = &p["presets"][k.parse::<usize>().unwrap()];
                    let key = format!("preset{k}");
                    let edit = s.edit == key;
                    let bind = s.binding == key;
                    let shortcut = field(entry, "key");
                    b.btn(
                        [x, y + 4., 76., size - 8.],
                        &format!("edit:{key}"),
                        if edit {
                            format!("{}│", s.input)
                        } else {
                            format!("{} ×", num(entry, "speed"))
                        },
                        edit,
                    );
                    b.btn(
                        [x + 86., y + 4., w - 126., size - 8.],
                        &format!("bind:{key}"),
                        if bind {
                            "Press a key…"
                        } else if shortcut.is_empty() {
                            "Set Shortcut"
                        } else {
                            shortcut
                        },
                        bind,
                    );
                    b.tool(
                        [x + w - 30., y + 5., 30., 30.],
                        &format!("delete:{k}"),
                        "close",
                        false,
                        "Remove speed",
                    );
                }
                _ => {}
            }
            y += size;
        };
        macro_rules! rows{($(($a:expr,$b:expr,$c:expr)),*$(,)?)=>{$(draw($a,$b,$c);)*}}
        match s.section {
            0 => {
                rows!(
                    ("title", "Appearance", ""),
                    ("choice", "Startup View", "startupPanel"),
                    ("choice", "Top Toolbar", "fixedTop"),
                    ("toggle", "Borderless Mode", "borderless"),
                    (
                        "note",
                        "Hides the controls when the pointer leaves the window or rests for 2 seconds.\nMove the mouse to bring them back.",
                        ""
                    ),
                    ("toggle", "Dark Mode", "dark"),
                    ("choice", "Font", "font"),
                    ("slider", "Text Size", "size"),
                    ("title", "Glass Effects", ""),
                    ("toggle", "rf-glass", "glass"),
                    ("slider", "Blur", "frost"),
                    ("slider", "Refraction", "refraction"),
                    ("slider", "Saturation", "saturation"),
                    ("slider", "Tint Intensity", "tint"),
                    ("slider", "Info Card Opacity", "cardTint")
                );
                draw(
                    "note",
                    match field(&look::status(self.hwnd), "state") {
                        "running" => "rf-glass · running",
                        "starting" => "Starting glass effects",
                        "off" => "Glass effects are off",
                        _ => "Glass failed to start. Using a solid background",
                    },
                    "",
                );
            }
            1 => {
                rows!(
                    ("title", "Playback & Output", ""),
                    ("toggle", "Remember Position", "resume"),
                    ("choice", "Hardware Decoding", "hw"),
                    ("choice", "HDR", "hdr"),
                    ("title", "Seek", ""),
                    ("choice", "Seek Mode", "seekMode"),
                    ("edit", "← Back (s)", "backward"),
                    ("edit", "→ Forward (s)", "forward"),
                    ("edit", "Ctrl + ← (s)", "ctrlBackward"),
                    ("edit", "Ctrl + → (s)", "ctrlForward"),
                    (
                        "note",
                        "Enter 1 to 600 seconds, then press Enter.\nHold Shift to switch between keyframe and exact seeking.",
                        ""
                    )
                );
            }
            2 => {
                rows!(
                    ("title", "NVIDIA RTX Video", ""),
                    ("toggle", "Video Super Resolution · VSR", "vsr"),
                    ("toggle", "RTX Video HDR", "rtx"),
                    (
                        "note",
                        "RTX HDR only converts SDR video. VSR upscales to 4K at most and skips video already in 4K.",
                        ""
                    ),
                    ("title", "Frame Interpolation · Which Engine", ""),
                    ("engineGuide", "", ""),
                    ("choice", "Engine", "interpolator"),
                    ("toggle", "Generate Intermediate Frames", "vfg"),
                    ("note", &self.vfg_state(), "")
                );
                if p["interpolator"] == "rife" {
                    draw("choice", "RIFE Quality", "rifeQuality");
                    draw(
                        "note",
                        "Quality limits the long edge used to generate frames. Original frames keep their resolution. Use 2× with High.\nRIFE is in beta and needs Vulkan. If playback stutters, lower the quality or turn interpolation off.\nWith RTX HDR on, fixed 3× and 4× cap VSR at 1620p and 1440p.",
                        "",
                    )
                } else if p["interpolator"] == "mvtools" {
                    draw("choice", "CPU Quality", "mvtoolsQuality");
                    draw(
                        "note",
                        "Only changes the resolution of generated frames. Original frames keep their quality. Start with Balanced at 2×, and switch to Performance if playback stutters.",
                        "",
                    );
                } else if sys.download.is_some() {
                    draw("button", "Cancel Download", "cancelDownload")
                } else if !sys.installed {
                    draw("button", "Download Components", "download");
                    draw("button", "View NVIDIA License Terms", "terms")
                }
                rows!(
                    ("choice", "Frame Rate Limit", "fpsLimit"),
                    ("choice", "Resolution Limit", "resLimit"),
                    ("choice", "Target Multiplier", "multiple")
                );
                if p["interpolator"] == "vfg" {
                    rows!(
                        ("toggle", "Adaptive for Faster 4K Playback", "adaptiveVfg"),
                        (
                            "note",
                            "When 4K video plays faster than 1×, adjusts generated frames to reach about 75 fps and keeps original frames first.",
                            ""
                        )
                    );
                }
                if !sys.warning.is_empty() {
                    draw("note", &sys.warning, "")
                }
            }
            3 => {
                rows!(
                    ("title", "Speed Shortcuts", ""),
                    ("bind", "Slow Down", "down"),
                    ("bind", "Speed Up", "up"),
                    ("bind", "Normal Speed", "normal"),
                    ("bind", "Toggle Speed", "toggle"),
                    ("choice", "Toggle Target", "fast"),
                    ("title", "Preset Speeds", "")
                );
                for i in 0..p["presets"].as_array().map_or(0, Vec::len) {
                    draw("preset", "", &i.to_string())
                }
                rows!(
                    ("button", "+  Add Preset Speed", "addRate"),
                    (
                        "note",
                        "Enter 0.25 to 4, then press Enter. Click the right button to record a shortcut. Esc cancels, Delete clears it.",
                        ""
                    )
                );
            }
            _ => {
                rows!(
                    ("title", "File Explorer", ""),
                    ("choice", "Open External Videos", "externalOpen"),
                    ("toggle", "Open in GlassPlayer", "menu"),
                    ("button", "Register and Set as Default App", "defaults"),
                    ("toggle", "Video Thumbnails", "thumb"),
                    (
                        "note",
                        "You choose the default player in Windows Settings.",
                        ""
                    ),
                    ("button", "Remove Windows Integration", "unregister"),
                    ("title", "GlassPlayer  1.1.0", ""),
                    ("toggle", "Check for Updates at Startup", "autoUpdate"),
                    (
                        "note",
                        if sys.status.is_empty() {
                            "Checks GitHub for the latest stable release"
                        } else {
                            &sys.status
                        },
                        ""
                    ),
                    (
                        "button",
                        if sys.checking {
                            "Checking…"
                        } else {
                            "Check for Updates"
                        },
                        "update"
                    ),
                    ("button", "Project Page", "home"),
                    ("button", "Releases", "releases"),
                    ("button", "Reset Player Settings", "reset")
                );
            }
        }
        y + 8.
    }
}

// Break between words. Only a word longer than a line is cut.
fn note_lines(label: &str, limit: usize) -> Vec<String> {
    let mut lines = vec![];
    for part in label.lines() {
        let mut line = String::new();
        for word in part.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            let used = line.chars().count();
            if used > 0 && used + 1 + word.len() > limit {
                lines.push(std::mem::take(&mut line))
            }
            while word.len() > limit {
                lines.push(word.drain(..limit).collect())
            }
            if !line.is_empty() {
                line.push(' ')
            }
            line.extend(word)
        }
        if !line.is_empty() {
            lines.push(line)
        }
    }
    lines
}

#[test]
fn notes_wrap_between_words() {
    assert_eq!(
        note_lines("one two three\nfour", 7),
        ["one two", "three", "four"]
    );
    assert_eq!(note_lines("abcdefgh ij", 4), ["abcd", "efgh", "ij"]);
}
#[test]
fn quality_choices_and_legacy_default() {
    assert_eq!(
        choices("rifeQuality", "rife"),
        choices("mvtoolsQuality", "mvtools")
    );
    let values: Vec<_> = choices("rifeQuality", "rife")
        .into_iter()
        .map(|(v, _)| v)
        .collect();
    assert_eq!(values, [json!(960), json!(1280), json!(1920)]);
    for value in values {
        assert_eq!(vfg::quality_cap(&value), value.as_i64().unwrap());
    }
    for prefs in [
        library::defaults(),
        json!({}),
        json!({"rifeQuality": 3840}),
        json!({"rifeQuality": "bad"}),
    ] {
        assert_eq!(vfg::quality_cap(&prefs["rifeQuality"]), 1280);
        assert_eq!(vfg::quality_cap(&prefs["mvtoolsQuality"]), 1280);
    }
    let mut prefs = json!({"rifeQuality":960,"mvtoolsQuality":1920,"multiple":4});
    for (engine, cap) in [("mvtools", Some(1920)), ("rife", Some(960)), ("vfg", None)] {
        prefs["interpolator"] = json!(engine);
        assert_eq!(vfg::engine_quality(&prefs), cap);
    }
}
#[test]
fn interpolation_factors_match_engine_and_migrate_saved_values() {
    for (engine, max) in [("mvtools", 4), ("rife", 4), ("vfg", 8)] {
        let list: Vec<i64> = choices("multiple", engine)
            .iter()
            .map(|(v, _)| v.as_i64().unwrap())
            .collect();
        assert_eq!(list, [0, -1].into_iter().chain(2..=max).collect::<Vec<_>>());
        for value in [0, -1, 1, 2, 3, 4, 5, 8] {
            let selected = vfg::factor(&json!({"interpolator":engine,"multiple":value}));
            assert!(list.contains(&selected));
            assert_eq!(selected, if value == 1 { 2 } else { value.min(max) });
        }
    }
}
