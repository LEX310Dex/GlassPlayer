use super::*;
pub fn choices(k: &str, engine: &str) -> Vec<(Value, String)> {
    let items: Vec<(&str, &str)> = match k {
        "interpolator" => {
            if vfg::preferred() == "vfg" {
                vec![
                    ("vfg", l!("NVIDIA VFG · Best", "NVIDIA VFG · 推荐")),
                    ("rife", l!("RIFE · Beta", "RIFE · 测试版")),
                    ("mvtools", "CPU · MVTools"),
                ]
            } else {
                vec![
                    ("rife", l!("RIFE · Beta", "RIFE · 测试版")),
                    ("mvtools", "CPU · MVTools"),
                    ("vfg", "NVIDIA VFG"),
                ]
            }
        }
        "language" => vec![
            ("auto", l!("Auto · Windows", "自动 · 跟随 Windows")),
            ("en", "English"),
            ("zh", "简体中文"),
        ],
        "startupPanel" => vec![
            ("queue", l!("Playlist", "播放列表")),
            ("history", l!("History", "播放历史")),
        ],
        "fixedTop" => vec![
            ("false", l!("Auto-hide", "悬浮隐藏")),
            ("true", l!("Always Shown", "固定显示")),
        ],
        "externalOpen" => vec![
            ("new", l!("New Window", "新窗口")),
            ("current", l!("Current Window", "当前窗口")),
        ],
        "hw" => vec![
            ("auto", l!("Auto · D3D11 First", "自动 · D3D11 优先")),
            ("copy", l!("D3D11 Copy-Back", "D3D11 回读")),
            ("no", l!("Software", "软件解码")),
        ],
        "hdr" => vec![
            ("auto", l!("Match Display", "适配显示器")),
            ("native", l!("Native HDR Output", "原生 HDR 输出")),
            ("sdr", l!("Tone Map to SDR", "映射到 SDR")),
        ],
        "seekMode" => vec![
            ("auto", l!("Fast Bar · Exact Keys", "进度条快 · 按键精确")),
            ("fast", l!("Fast · Keyframes", "快速 · 关键帧")),
            ("exact", l!("Exact · Set Time", "精确 · 指定时间")),
        ],
        "rifeQuality" | "mvtoolsQuality" => vec![
            ("960", l!("Performance · 960 px", "性能 · 960 px")),
            ("1280", l!("Balanced · 1280 px", "均衡 · 1280 px")),
            ("1920", l!("High · 1920 px", "高质量 · 1920 px")),
        ],
        "fpsLimit" => vec![
            ("-1", l!("≤ Half Refresh Rate", "≤ 屏幕刷新率的一半")),
            ("24", "≤ 24 fps"),
            ("30", "≤ 30 fps"),
            ("60", "≤ 60 fps"),
            ("0", l!("No Limit", "不限")),
        ],
        "resLimit" => vec![
            ("720", "≤ 720p"),
            ("1080", "≤ 1080p"),
            ("1440", "≤ 1440p"),
            ("2160", "≤ 4K"),
            ("0", l!("No Limit", "不限")),
        ],
        "multiple" => vec![
            ("0", l!("Auto · Refresh Rate", "自动 · 屏幕刷新率")),
            ("-1", l!("Auto · Half Refresh", "自动 · 半刷新率")),
            ("2", "2×"),
            ("3", "3×"),
            ("4", "4×"),
            ("5", "5×"),
            ("6", "6×"),
            ("7", "7×"),
            ("8", "8×"),
        ],
        _ => vec![],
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
                    (
                        "vfg",
                        "VFG",
                        "NVIDIA RTX",
                        l!("40 / 50 series preferred", "40 / 50 系列优先"),
                    ),
                    (
                        "rife",
                        "RIFE",
                        l!("Vulkan GPU", "Vulkan 独显"),
                        l!("RTX 20/30, RX, Arc", "如 RTX 20/30、RX、Arc"),
                    ),
                    (
                        "mvtools",
                        "MVTools",
                        l!("Integrated or busy GPU", "核显或显卡繁忙"),
                        l!("6+ CPU cores", "建议 6 核以上 CPU"),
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
                        l!(", ", "，")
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
                for line in note_lines(label, w / (fs - 1.)) {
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
                        l!("Press a key…", "请按快捷键…").into()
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
                            l!("Press a key…", "按下快捷键…")
                        } else if shortcut.is_empty() {
                            l!("Set Shortcut", "设置按键")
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
                        l!("Remove speed", "移除倍速"),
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
                    ("title", l!("Appearance", "外观"), ""),
                    (
                        "choice",
                        l!("Language · 语言", "语言 · Language"),
                        "language"
                    ),
                    ("choice", l!("Startup View", "启动时显示"), "startupPanel"),
                    ("choice", l!("Top Toolbar", "顶部工具栏"), "fixedTop"),
                    ("toggle", l!("Borderless Mode", "无边框模式"), "borderless"),
                    (
                        "note",
                        l!(
                            "Hides the controls when the pointer leaves the window or rests for 2 seconds.\nMove the mouse to bring them back.",
                            "移出窗口或静止 2 秒后隐藏工具栏。\n移动鼠标即可唤回。"
                        ),
                        ""
                    ),
                    ("toggle", l!("Dark Mode", "深色模式"), "dark"),
                    ("choice", l!("Font", "界面字体"), "font"),
                    ("slider", l!("Text Size", "文字大小"), "size"),
                    ("title", l!("Glass Effects", "玻璃效果"), ""),
                    ("toggle", "rf-glass", "glass"),
                    ("slider", l!("Blur", "磨砂度"), "frost"),
                    ("slider", l!("Refraction", "折射度"), "refraction"),
                    ("slider", l!("Saturation", "饱和度"), "saturation"),
                    ("slider", l!("Tint Intensity", "色调浓度"), "tint"),
                    ("slider", l!("Info Card Opacity", "信息卡浓度"), "cardTint")
                );
                draw(
                    "note",
                    match field(&look::status(self.hwnd), "state") {
                        "running" => l!("rf-glass · running", "rf-glass · 正在渲染"),
                        "starting" => l!("Starting glass effects", "正在启动玻璃渲染"),
                        "off" => l!("Glass effects are off", "已关闭玻璃渲染"),
                        _ => l!(
                            "Glass failed to start. Using a solid background",
                            "初始化失败，已切换为纯色"
                        ),
                    },
                    "",
                );
            }
            1 => {
                rows!(
                    ("title", l!("Playback & Output", "播放与输出"), ""),
                    ("toggle", l!("Remember Position", "记住播放进度"), "resume"),
                    ("choice", l!("Hardware Decoding", "硬件解码"), "hw"),
                    ("choice", "HDR", "hdr"),
                    ("title", l!("Seek", "跳转"), ""),
                    ("choice", l!("Seek Mode", "定位方式"), "seekMode"),
                    ("edit", l!("← Back (s)", "← 后退（秒）"), "backward"),
                    ("edit", l!("→ Forward (s)", "→ 前进（秒）"), "forward"),
                    ("edit", l!("Ctrl + ← (s)", "Ctrl + ←（秒）"), "ctrlBackward"),
                    ("edit", l!("Ctrl + → (s)", "Ctrl + →（秒）"), "ctrlForward"),
                    (
                        "note",
                        l!(
                            "Enter 1 to 600 seconds, then press Enter.\nHold Shift to switch between keyframe and exact seeking.",
                            "可输入 1 到 600 秒，回车确认。\n按住 Shift 临时切换关键帧和精确定位。"
                        ),
                        ""
                    )
                );
            }
            2 => {
                rows!(
                    ("title", l!("NVIDIA RTX Video", "NVIDIA RTX 视频增强"), ""),
                    (
                        "toggle",
                        l!("Video Super Resolution · VSR", "视频超分辨率 · VSR"),
                        "vsr"
                    ),
                    ("toggle", l!("RTX Video HDR", "RTX 视频 HDR"), "rtx"),
                    (
                        "note",
                        l!(
                            "RTX HDR only converts SDR video. VSR upscales to 4K at most and skips video already in 4K.",
                            "RTX HDR 仅转换 SDR 片源。VSR 最高放大至 4K，已达 4K 时跳过。"
                        ),
                        ""
                    ),
                    (
                        "title",
                        l!("Frame Interpolation · Which Engine", "帧生成 · 选用建议"),
                        ""
                    ),
                    ("engineGuide", "", ""),
                    ("choice", l!("Engine", "插帧引擎"), "interpolator"),
                    (
                        "toggle",
                        l!("Generate Intermediate Frames", "生成中间帧"),
                        "vfg"
                    ),
                    ("note", &self.vfg_state(), "")
                );
                if p["interpolator"] == "rife" {
                    draw("choice", l!("RIFE Quality", "RIFE 画质"), "rifeQuality");
                    draw(
                        "note",
                        l!(
                            "Quality limits the long edge used to generate frames. Original frames keep their resolution. Use 2× with High.\nRIFE is in beta and needs Vulkan. If playback stutters, lower the quality or turn interpolation off.\nWith RTX HDR on, fixed 3× and 4× cap VSR at 1620p and 1440p.",
                            "画质限制补帧计算的长边，原帧保持原分辨率。高质量建议搭配 2×。\nRIFE 测试版需 Vulkan。卡顿时请降低画质或关闭插帧。\n同开 RTX HDR 时，固定 3× 和 4× 的 VSR 放大上限分别为 1620p 和 1440p。"
                        ),
                        "",
                    )
                } else if p["interpolator"] == "mvtools" {
                    draw("choice", l!("CPU Quality", "CPU 画质"), "mvtoolsQuality");
                    draw(
                        "note",
                        l!(
                            "Only changes the resolution of generated frames. Original frames keep their quality. Start with Balanced at 2×, and switch to Performance if playback stutters.",
                            "只调整补帧计算分辨率，原帧保留原画质。建议从均衡 2× 开始，卡顿时切换到性能档。"
                        ),
                        "",
                    );
                } else if sys.download.is_some() {
                    draw(
                        "button",
                        l!("Cancel Download", "取消下载"),
                        "cancelDownload",
                    )
                } else if !sys.installed {
                    draw("button", l!("Download Components", "下载组件"), "download");
                    draw(
                        "button",
                        l!("View NVIDIA License Terms", "查看 NVIDIA 许可说明"),
                        "terms",
                    )
                }
                rows!(
                    ("choice", l!("Frame Rate Limit", "帧率条件"), "fpsLimit"),
                    ("choice", l!("Resolution Limit", "分辨率条件"), "resLimit"),
                    ("choice", l!("Target Multiplier", "目标倍率"), "multiple")
                );
                if p["interpolator"] == "vfg" {
                    rows!(
                        (
                            "toggle",
                            l!("Adaptive for Faster 4K Playback", "4K 倍速自适应插帧"),
                            "adaptiveVfg"
                        ),
                        (
                            "note",
                            l!(
                                "When 4K video plays faster than 1×, adjusts generated frames to reach about 75 fps and keeps original frames first.",
                                "加速播放 4K 视频时，按约 75 fps 的输出目标调整补帧数量，优先保留原始帧。"
                            ),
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
                    ("title", l!("Speed Shortcuts", "倍速快捷键"), ""),
                    ("bind", l!("Slow Down", "降低倍速"), "down"),
                    ("bind", l!("Speed Up", "提高倍速"), "up"),
                    ("bind", l!("Normal Speed", "恢复原速"), "normal"),
                    ("bind", l!("Toggle Speed", "切换倍速"), "toggle"),
                    ("choice", l!("Toggle Target", "切换目标"), "fast"),
                    ("title", l!("Preset Speeds", "固定倍速"), "")
                );
                for i in 0..p["presets"].as_array().map_or(0, Vec::len) {
                    draw("preset", "", &i.to_string())
                }
                rows!(
                    (
                        "button",
                        l!("+  Add Preset Speed", "＋  添加固定倍速"),
                        "addRate"
                    ),
                    (
                        "note",
                        l!(
                            "Enter 0.25 to 4, then press Enter. Click the right button to record a shortcut. Esc cancels, Delete clears it.",
                            "输入 0.25 到 4，回车确认。点击右侧录入快捷键，按 Esc 取消，Delete 清除按键。"
                        ),
                        ""
                    )
                );
            }
            _ => {
                rows!(
                    ("title", l!("File Explorer", "资源管理器"), ""),
                    (
                        "choice",
                        l!("Open External Videos", "外部视频打开方式"),
                        "externalOpen"
                    ),
                    (
                        "toggle",
                        l!("Open in GlassPlayer", "在 GlassPlayer 中打开"),
                        "menu"
                    ),
                    (
                        "button",
                        l!("Register and Set as Default App", "注册并设置默认应用"),
                        "defaults"
                    ),
                    ("toggle", l!("Video Thumbnails", "视频缩略图"), "thumb"),
                    (
                        "note",
                        l!(
                            "You choose the default player in Windows Settings.",
                            "默认播放器由你在 Windows 设置中选择。"
                        ),
                        ""
                    ),
                    (
                        "button",
                        l!("Remove Windows Integration", "撤销系统集成"),
                        "unregister"
                    ),
                    ("title", "GlassPlayer  1.1.0", ""),
                    (
                        "toggle",
                        l!("Check for Updates at Startup", "启动时自动检查更新"),
                        "autoUpdate"
                    ),
                    (
                        "note",
                        if sys.status.is_empty() {
                            l!(
                                "Checks GitHub for the latest stable release",
                                "检查 GitHub 上的最新正式版"
                            )
                        } else {
                            &sys.status
                        },
                        ""
                    ),
                    (
                        "button",
                        if sys.checking {
                            l!("Checking…", "检查中…")
                        } else {
                            l!("Check for Updates", "检查更新")
                        },
                        "update"
                    ),
                    ("button", l!("Project Page", "项目主页"), "home"),
                    ("button", l!("Releases", "发布页"), "releases"),
                    (
                        "button",
                        l!("Reset Player Settings", "重置播放器设置"),
                        "reset"
                    )
                );
            }
        }
        y + 8.
    }
}

/// How wide a character is, in font sizes. Chinese ones are square.
fn em(c: char) -> f32 {
    if (c as u32) < 0x2e80 { 0.48 } else { 1. }
}
/// Lines of at most this many font sizes. They break between words and between Chinese characters,
/// but not before a mark that belongs to the character in front of it.
fn note_lines(label: &str, limit: f32) -> Vec<String> {
    let mut lines = vec![];
    for part in label.lines() {
        let mut pieces: Vec<String> = vec![];
        let mut joined = false;
        for c in part.chars() {
            let wide = (c as u32) >= 0x2e80;
            let follows = "。，、！）".contains(c) || joined && !wide && c != ' ';
            match pieces.last_mut() {
                Some(piece) if follows => piece.push(c),
                _ => pieces.push(c.into()),
            }
            joined = !wide && c != ' ';
        }
        let width = |s: &str| s.chars().map(em).sum::<f32>();
        let mut line = String::new();
        for piece in pieces {
            if !line.is_empty() && width(&line) + width(&piece) > limit {
                lines.push(std::mem::take(&mut line))
            }
            // A word longer than a line is cut.
            for c in piece.chars() {
                if !line.is_empty() && width(&line) + em(c) > limit && !"。，、！） ".contains(c)
                {
                    lines.push(std::mem::take(&mut line))
                }
                line.push(c)
            }
        }
        lines.push(line)
    }
    lines
        .into_iter()
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect()
}

#[test]
fn notes_wrap_between_words() {
    assert_eq!(
        note_lines("one two three\nfour", 7.5 * 0.48),
        ["one two", "three", "four"]
    );
    assert_eq!(
        note_lines("abcdefgh ij", 4.2 * 0.48),
        ["abcd", "efgh", "ij"]
    );
    // A full stop stays with its sentence, and a name in one piece.
    assert_eq!(note_lines("移动鼠标。即可", 5.), ["移动鼠标。", "即可"]);
    assert_eq!(
        note_lines("需要 Vulkan 支持", 5.),
        ["需要", "Vulkan 支", "持"]
    );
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
