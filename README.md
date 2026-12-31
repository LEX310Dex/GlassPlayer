<p align="center">
  <img src="assets/app.png" width="88" alt="GlassPlayer">
</p>
<h1 align="center">GlassPlayer</h1>
<p align="center">
  A local video player for Windows, written in Rust with a <strong><a href="https://github.com/gelenmedya/rf-gpui">native GPUI interface</a></strong> and the libmpv playback engine<br>
  Featuring real-time glass effects, hardware decoding, native HDR output, and Dolby Vision tone mapping<br>
  Optional NVIDIA RTX Video Super Resolution and RTX Video HDR, with frame interpolation via NVIDIA VFG, RIFE, or CPU MVTools
</p>
<p align="center">
  <a href="./README.zh-CN.md">简体中文（原版说明）</a> · <strong>English</strong>
</p>
<p align="center">
  <a href="#playlists">Playlists</a> ·
  <a href="#glass-effects">Glass Effects</a> ·
  <a href="#video-and-color">Video and Color</a> ·
  <a href="#frame-interpolation">Frame Interpolation</a> ·
  <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> ·
  <a href="#building-from-source">Building from Source</a>
</p>

![GlassPlayer in dark mode, playing a video of a sailboat on a lake in the morning light, with mint-green playback controls along the bottom](docs/images/playback.webp)

Drop a video or an entire season into the window. Single-click the video to pause or resume playback, or double-click to toggle fullscreen. In fullscreen, move the pointer to the bottom edge of the screen to reveal the playback controls, and press **Esc** to exit. You can close the player halfway through a video: GlassPlayer remembers your playback position for each file, along with the window’s last size and position.

## English Edition

This is a modified version of [GlassPlayer 1.1.0](https://github.com/Evelynn226/GlassPlayer) by [Evelynn226](https://github.com/Evelynn226), who made the player itself: the glass interface, the playback engine, HDR and frame interpolation. [LEX310Dex](https://github.com/LEX310Dex) translated it to English and made the changes below in December 2026. It has the same licence, [GPL-3.0](LICENSE).

| | GlassPlayer 1.1.0 | English edition |
| --- | --- | --- |
| **Language** | Chinese only | English and Chinese everywhere: menus, settings, tooltips, dialogs, errors and the File Explorer menu. It follows Windows, or your choice |
| **Pop-out window** | None | Press **P** and the video floats above your other apps |
| **Opening a video** | A built-in file browser with Back, This PC, Up, System and Browse | One button, then the file window you already know |
| **File managers that replace the Windows dialog** | The dialog was ended after 6 seconds | Works |
| **Settings and window buttons** | Hidden until the pointer reaches the top edge | Always visible, with a labelled **Settings** button |
| **Toolbar in fullscreen** | Never shown | Shown at the top edge, with Exit Fullscreen and Close |
| **Playlist toolbar** | Up to four buttons and always a tab | **Add Videos**, **Add Folder** and a menu. Tabs appear with the second list |
| **Motion** | Instant changes | A short splash and soft transitions, with no work at rest |
| **First start** | An empty playlist beside the start screen | One button: **Open Video** |

![The playlist beside a playing video. The toolbar at the top has a labelled Settings button, and all video controls are together at the bottom.](docs/images/english/playlist.webp)

### Pop-out window

<img src="docs/images/english/pop-out.webp" width="480" alt="The pop-out window with play and pause in the middle, a seek bar below, and buttons to go back, mute and close.">

Press **P**, or the button beside fullscreen. The player becomes a small window in the corner, in the shape of the video and above all others. Drag it by the picture and resize it at its edges. The controls show while the pointer is over it. **Esc**, **P** or a double-click brings the player back to where it was, also when it was maximized. Its Close button closes the player.

### One button to open a video

![The start screen with a single Open Video button.](docs/images/english/start.webp)

### Two languages

The player speaks the language of Windows: Chinese on a Chinese Windows, English on any other. **Settings → Look → Language** changes it at once, without a restart. In the code both texts stand side by side, as in `l!("Open Video", "打开视频")`, so the compiler does not let one be forgotten.

### Splash and transitions

The logo appears first, where the start screen has it, and the rest comes up around it in under a second. It already takes clicks meanwhile, and a video opened from File Explorer starts without it. Buttons light up softly, switches slide, play turns into pause, and panels, menus and the fullscreen controls fade.

Frames are drawn for this only while something moves. On the test computer, CPU use at rest and during playback was the same with and without it. It follows **Animation effects** in Windows, and **Settings → Look → Animations** turns it off.

### Smaller changes

- Text wraps between words or Chinese characters, and columns and tooltips have room for both languages.
- With several subtitle languages in a file, the one of the interface is chosen first.
- Settings from GlassPlayer 1.1.0 are kept. The toolbar is switched to always visible once, and you can hide it again under **Settings → Look → Top Toolbar**.
- Four more tests cover the wrapping of text, the size of the pop-out and the transitions.

### Good to know

- There is no installer of this edition yet. [Build it from source](#building-from-source). The setup wizard in `installer/` is still in Chinese.
- The update check still looks at the original project. Its releases do not have these changes.
- This edition has been tried on Windows 11 with Intel Iris Xe graphics. The NVIDIA features are unchanged and were not tried here.

## Why the Author Built It

> Take image viewers, for example: I’ve never found one I was completely happy with. Open-source viewers often have incomplete support for newer formats like AVIF and JXL, and full HDR display support is especially hard to find. Some also fall short in interface design, interaction details, or animation smoothness, while packing in features I rarely need.
>
> Some closed-source commercial apps handle HDR well, but their closed ecosystems and pricing models don’t work for me. So I decided to use Rust to rebuild a few of the apps I use most, from scratch.
>
> The idea is simple: keep the features I actually use, rather than trying to do everything. That leaves more time for performance, responsive interactions, visual design, and the small details that make an app feel good to use.
>
> I want these apps to be simple, smooth, and good-looking. Fewer features I don’t need, more care in the ones I use every day.

> If you enjoy the Glass projects, please give this repository a star in the top right. Thank you! 🙏

### 🎉 Try [GlassImage](https://github.com/Evelynn226/GlassImage), an elegant image viewer that pairs well with GlassPlayer.

## Getting Started

1. [Build this edition from source](#building-from-source), or download the original, in Chinese, from [its releases](https://github.com/Evelynn226/GlassPlayer/releases).
2. With the installer, choose a folder your account can write to, such as `D:\GlassPlayer`. You don’t need administrator privileges or a separate codec pack. If you’re upgrading from an earlier version, close the player first, then install over the existing copy in the same folder. This preserves your settings, playlists, playback history, and downloaded VFG components.
3. Press **Ctrl + O** to open a video, or drag files or folders into the window. Press **T** to switch audio tracks, select subtitles, or load a local subtitle file.

GlassPlayer supports Windows 10 version 2004 (build 19041) or later on x64. Windows 11 and a recent graphics driver are recommended. As of **1.0.0**, GlassPlayer no longer requires the WebView2 Runtime. You don’t need an NVIDIA GPU for standard playback.

> GlassPlayer has only been tested on PCs with NVIDIA GPUs so far. If you encounter a problem on another setup, please report it in [Issues](https://github.com/Evelynn226/GlassPlayer/issues).

## Playlists

GlassPlayer opens to the playlist when there is something in it. Use **History (H)** and **Playlist (L)** in the lower-right corner to switch between them at any time. Under **Settings → Appearance**, you can make playback history the startup view or hide the top toolbar until you move the pointer to the top of the window.

Click **Add Videos** to append files to the current playlist, or **Add Folder** to create a tab for an entire series. You can select multiple folders at once; each gets its own tab. Scanning runs in the background, and the playlist shows how many videos have been found so far. You can cancel at any time. Click a season name to expand or collapse its nested folders. GlassPlayer remembers which folders are collapsed without changing the playback order. The thin bar below each entry shows your progress, and **Last Played** marks the most recently played video.

To open a video in a new window, right-click it or click **⋯** on its entry. Videos opened from File Explorer also open in a new window by default. To change this, go to **Settings → System → Open External Videos** and select **Current Window**. GlassPlayer restores your last playback speed when it restarts.

![Dark-mode playlist with separate tabs for Mountains and Lakes, Travel Diary, and Short Clips, showing six videos with thumbnails, durations, and codec information](docs/images/playlist.webp)

- **Find a clip.** Choose **Show Thumbnails** in the **⋯** menu to find videos by their previews. The playlist reads duration, resolution, frame rate, codec, and file size as needed. Closing a tab removes the folder from the playlist without deleting any files from disk.
- **Pick up where you left off.** Press **H** to open playback history. Progress is saved by file path, so moving or renaming a file makes it count as a new file. If the saved position is within about two seconds of either the beginning or the end, playback starts from the beginning.
- **Change the playback order.** Use the playback mode button on the bottom bar to switch between sequential playback, repeat playlist, repeat one, and shuffle.

During playback, the right-side panel overlays the video, so opening or closing it doesn’t resize the picture. Press **I** to open the video info card. Drag the card’s lower-right corner or the right-side panel’s lower-left corner to resize both dimensions at once. To adjust just one dimension, drag the inner edge or the bottom edge. Double-click a resize handle to restore the default size. The video info card, playlist, settings, history, and audio and subtitle panel each remember their own size.

## Glass Effects

GlassPlayer uses [rf-gpui](https://github.com/gelenmedya/rf-gpui), the RustyFiles fork of GPUI, to draw the playback controls, playlist, settings, and video info card. [rf-glass](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass) renders the desktop behind the window in real time. libmpv renders the video in a separate D3D11 window, so changing the glass saturation or tint intensity won’t affect the video’s colors. When the aspect ratios don’t match, black bars preserve the original picture without stretching or cropping it.

![A blue lake scene in light mode, with the settings panel on the right showing theme, font, font size, and four glass effect controls](docs/images/appearance.webp)

Press **Ctrl + ,** to open Settings. Under **Appearance**, choose a dark or light theme, a system font, and a font size. The screenshot above uses **52** for blur, **80** for refraction, **69** for saturation, and **48** for tint intensity.

| What you want | What to adjust |
| --- | --- |
| Make desktop text less distracting behind the playlist | Increase blur and raise tint intensity slightly |
| Bring out the wallpaper’s colors | Lower tint intensity and increase saturation |
| Make the edges of the glass look more refracted | Increase refraction |
| Adjust the video info card’s background independently | Adjust **Info Card Opacity** (0–100, default 50). Higher values show less of the video behind the card |
| Use a solid background | Turn off **rf-glass** to stop capturing the desktop for the glass background |

When the window is maximized, the title bar and playback controls use a translucent acrylic effect. Restoring the window brings back your chosen edge refraction.

Enable **Borderless Mode** under **Settings → Appearance** to hide the controls during playback when the pointer leaves the window or stays still for about two seconds. Move the pointer again to bring them back. This option is off by default.

## Seeking and Playback Speed

**Find scenes quickly or seek to an exact moment.** By default, clicking the seek bar first jumps to a nearby keyframe. If that lands more than 1.5 seconds from the target time, the player automatically performs an exact seek. Press **← / →** to seek backward or forward by exactly five seconds. If the video has widely spaced keyframes, hold **Shift** and click the seek bar to seek directly to the target time. Holding **Shift** while pressing an arrow key temporarily switches to fast seeking instead.

Drag the seek bar with the left mouse button held down to preview the video as you scrub. Release the mouse button to jump to that position. **Ctrl + ← / →** jumps backward or forward by 30 seconds by default. Under **Settings → Seeking**, you can set all four intervals independently, from 1 to 600 seconds. For example, when watching a course, you might set backward seeking to 3 seconds and forward seeking to 15 seconds.

**Assign shortcuts to your favorite speeds.** Under **Settings → Playback Speed → Preset Speeds**, add any speed from **0.25× to 4×** in increments of 0.01. Click the button on the right to record a shortcut, press **Esc** to cancel, or press **Delete** to clear it. Pitch correction is enabled during playback. By default, **V** toggles between normal speed and 2×.

## Video and Color

Press **I** to open the video info card in the upper-left corner. Its frosted background picks up colors from the video behind it. Expand **More Details** to see audio and video parameters and active filters. Check **Decoder** to verify that hardware decoding is active, or compare **Source Frame Rate** with **Current Frame Rate** to see the effect of frame interpolation.

<p align="center">
  <img src="docs/images/info.webp" width="760" alt="Close-up of the video info card showing source and current frame rates, display output, D3D11 hardware decoding, and dropped frames">
</p>

**Current Frame Rate** is estimated from filter output timestamps and playback speed. What actually appears on screen also depends on dropped frames, display refresh rate, and system compositing.

### Supported Formats

| Type | Supported examples |
| --- | --- |
| Common containers | MP4, MKV, WebM, MOV, M4V, AVI, FLV, WMV, TS, M2TS, MPEG, VOB, OGV, RMVB |
| Video codecs | H.264 / AVC, H.265 / HEVC, VP8, VP9, AV1 |
| External subtitles | SRT, ASS, SSA, VTT, SUB, IDX, SUP. GlassPlayer can find subtitles with matching filenames automatically, or you can drag them into the player |

GlassPlayer prefers D3D11 hardware decoding by default. It can fall back to software decoding when the codec, bit depth, chroma subsampling, or resolution exceeds your GPU’s capabilities. If you encounter display issues, try **D3D11 Copy-Back** or **Software Decoding** under **Settings → Seeking → Playback & Output**.

GlassPlayer identifies `.mpv` and `.mvp` files by their contents. Some `.mvp` files are editing projects and must be exported as videos from the original application. Encrypted or DRM-protected content is not supported.

### HDR and Dolby Vision

**Match Display** is the default. To change the output mode, go to **Settings → Seeking → Playback & Output → HDR**.

- **Native HDR Output** requires Windows HDR to be enabled and HDR support across the entire output chain, including the display. The player provides the display with information about the source color space and static metadata.
- **Tone Map to SDR** is intended for standard displays. It compresses highlights into the SDR display range.
- **Dolby Vision:** FFmpeg and libplacebo read supported RPU dynamic metadata and tone map the video for the target display. This path does not pass through a Dolby Vision signal or guarantee full reconstruction of dual-layer FEL content. If preserving dynamic metadata is a priority, turn off RTX post-processing and frame interpolation.

### NVIDIA Video Enhancements

Enable these features individually under **Settings → Enhancements**. Both are off by default. Results depend on your GPU, driver settings, and source video.

| Option | What it does |
| --- | --- |
| RTX Video Super Resolution (VSR) | Requests up to 2× upscaling based on the source dimensions, capped at 3840 pixels on the long edge and 2160 on the short edge. Skips upscaling if the source is already at the limit |
| RTX Video HDR | Converts SDR video to HDR. Not needed for native HDR video |

## Frame Interpolation

Starting with **1.1.0**, GlassPlayer can generate intermediate frames with **RIFE** or **CPU MVTools** as well as NVIDIA VFG. Press **Ctrl + ,**, open **Settings → Enhancements**, choose a **Frame Interpolation Engine**, and turn on **Generate Intermediate Frames**. Start with **2×**. GlassPlayer inserts one frame between each pair of original frames, bringing a 24 fps film to 48 fps at normal speed without changing its running time or audio pitch.

| Engine | Recommended hardware | Fixed multipliers | Availability |
| --- | --- | --- | --- |
| **NVIDIA VFG** | GeForce RTX 40 or 50 series | 2×–8× | Download on first use |
| **RIFE · Beta** | A dedicated GPU with Vulkan support, such as a GeForce RTX 20 or 30 series, AMD Radeon RX, or Intel Arc | 2×, 3×, 4× | RIFE 4.22 Lite included |
| **CPU MVTools** | Integrated graphics or a busy GPU. A CPU with at least six cores is recommended | 2×, 3×, 4× | MVTools 29 included |

![GlassPlayer 1.1.0 with CPU MVTools set to Balanced on the right. The info card on the left shows 24 fps input and 48 fps output.](docs/images/interpolation.webp)

**Choosing a quality preset.** RIFE uses a neural network to predict intermediate frames. MVTools uses the CPU to estimate how far objects move between frames and in which direction. Both offer three presets that limit the resolution used to generate intermediate frames. Original frames retain their native resolution. GlassPlayer remembers the multiplier for each engine and saves separate quality presets for RIFE and MVTools.

| Preset | Long-edge limit | When to use it |
| --- | ---: | --- |
| Performance | 960 px | If 4K playback or higher multipliers cause stuttering |
| **Balanced (default)** | **1280 px** | Everyday viewing. Start at 2× |
| High Quality | 1920 px | For fine text and edge detail. Try 2× first |

Both engines compare adjacent source frames to preserve stationary lettering and high-contrast edges. This reduces flicker in burned-in subtitles over moving backgrounds. Fast motion, occlusion, and scene changes can still produce artifacts.

> **If playback stutters**, press **I** to check **Current Frame Rate** and **Dropped Frames**. If the drop count keeps rising, try 2× first, then lower the quality preset or temporarily disable VSR and RTX Video HDR. RIFE is in beta. If stuttering persists, switch engines or turn off interpolation.

<details>
<summary><strong>Automatic multipliers, playback conditions, and 4K at higher speeds</strong></summary>

- Interpolation is off by default. When first enabled, it applies 2× interpolation to videos up to 4K with a frame rate no higher than half the display refresh rate. You can change both limits in Settings. If a video falls outside those limits, the panel shows why interpolation was skipped.
- **Target Multiplier** lets you choose a fixed multiplier or let GlassPlayer select a whole-number multiplier based on the full or half refresh rate, up to the engine’s limit. On displays below 100 Hz, the half-refresh option uses the full refresh rate.
- In automatic mode, RIFE can generate fewer frames under heavy load. VFG enables **Adaptive Interpolation for Faster 4K Playback** by default. At speeds above 1×, it adjusts the number of generated frames to target about 75 fps while prioritizing original frames.
- With both VSR and RTX Video HDR enabled, fixed 3× and 4× RIFE interpolation cap VSR upscaling at 2880 × 1620 and 2560 × 1440 respectively. Native 4K video retains its original resolution.

</details>

<details>
<summary><strong>Download NVIDIA VFG on demand</strong></summary>

Select **NVIDIA VFG**, click **Download Components**, review the [license terms](licenses/NVIDIA-VFG.txt), and select **Agree and Enable**. GlassPlayer downloads about **179.1 MiB** from NVIDIA’s official distribution source and verifies each file’s SHA-256 checksum. The installed components take up about **204 MiB**. Keep **500 MiB** of temporary disk space available.

The components are stored in `Components\VFG-1.3.1` under the installation folder, so you don’t need to download them again when you re-enable VFG. Python, PyTorch, and the CUDA Toolkit are not required. Standard playback, RIFE, MVTools, VSR, and RTX Video HDR do not trigger this download.

</details>

## Keyboard Shortcuts

| Action | Default shortcut |
| --- | --- |
| Open video / Open Settings | `Ctrl + O` / `Ctrl + ,` |
| Play or pause / Stop / Mute | `Space` / `S` / `M` |
| Seek backward or forward (5 seconds by default) / Adjust volume (up to 200%) | `←` `→` / `↑` `↓` |
| Longer jump backward or forward (30 seconds by default) | `Ctrl + ←` / `Ctrl + →` |
| Temporarily switch between fast and exact seeking | Hold `Shift` and click the seek bar or press `←` or `→` |
| Previous / Next | `Page Up` / `Page Down` |
| Previous frame / Next frame | `,` / `.` |
| Slow down / Speed up / Reset to normal speed | `[` / `]` / `Backspace` |
| Toggle between normal speed and the configured speed | `V` |
| Video info / Audio tracks and subtitles | `I` / `T` |
| Playlist / Playback history | `L` / `H` |
| Pop out the video, and back | `P` |
| Toggle fullscreen / Close a panel or exit fullscreen | Double-click the video, `F`, or `F11` / `Esc` |

## Windows Integration

- **Context menu and default apps.** After installation, right-click a video and choose **Open in GlassPlayer**. On Windows 11, this may appear under **Show more options**. To associate GlassPlayer with file extensions, click **Register and Set as Default App** under **Settings → System**, then confirm in Windows.
- **File Explorer thumbnails.** Enable **Video Thumbnails**, then switch File Explorer to **Medium icons** or **Large icons**. This setting is independent of playlist thumbnails. Turn it off before moving the installation folder to restore the previous thumbnail handler.
- **Updates and data.** By default, GlassPlayer checks for stable releases on GitHub at startup. When a new version is available, a green dot appears on the Settings button. You decide whether to download and install it. You can disable automatic checks at the bottom of Settings. Preferences, playlists, playback history, and window position are stored in `%LOCALAPPDATA%\GlassPlayer\settings.json` and are kept after uninstalling.

## 🎉 Related Lightweight Apps Rebuilt in Rust (In Development)

- 🌟 [GlassImage](https://github.com/Evelynn226/GlassImage) — Versatile image viewer
- 🌟 [GlassReader](https://github.com/Evelynn226/GlassReader) — All-in-one PDF, Markdown, and EPUB reader
- 🌟 [GlassPlayer](https://github.com/Evelynn226/GlassPlayer) — Modern video player
- [GlassClip](https://github.com/Evelynn226/GlassClip) — Clipboard manager
- [GlassZip](https://github.com/Evelynn226/GlassZip) — Archive tool
- [GlassPulse](https://github.com/Evelynn226/GlassPulse) — Performance monitoring overlay
- [GlassNote](https://github.com/Evelynn226/GlassNote) — Text and code editor

## 😊 Glass Series Q&A

<details>
<summary>📌 Why did you start Glass?</summary>

> I care a lot about visual design, and I spent years using a Mac. As AI tools evolved, I gradually moved to Windows. I’d grown used to Apple’s clean, elegant design, and it was hard to find Windows apps that felt right to me. So I decided to build the apps I wanted to use.
>
> Special thanks to [RustyFiles](https://github.com/gelenmedya/rustyfiles) for inspiring this project.

</details>

<details>
<summary>📌 Will Glass come to other platforms?</summary>

> I started these projects to meet my own needs, so I’m not planning to spend extra time on ports or cross-platform compatibility testing for now. I develop and test all the apps on my own setup, with the latest Windows 11 release, an NVIDIA RTX 40-series GPU, and a 4K 160 Hz HDR display.

</details>

<details>
<summary>📌 What tools do you use?</summary>

> I draw the prototypes for every app myself. For development, I use two leading commercial AI models from O and A, drawing on each model’s strengths to write and refine the code.

</details>

<details>
<summary>📌 What’s next?</summary>

> I’ve switched over to Glass apps on my own PC. Once I’ve fixed a few remaining bugs, I plan to focus on maintenance. I’ll save major updates for features that really earn their place. If you have a suggestion, please open an issue. I may also add entirely new apps to the Glass series in the future.

</details>

## Building from Source

You’ll need Windows x64, the stable Rust toolchain for MSVC, Visual Studio C++ Build Tools, the Windows SDK, PowerShell, curl, and a version of tar with 7z support. The first build requires an internet connection to download dependencies, including pinned versions of rf-gpui, rf-glass, libmpv, VapourSynth, the RIFE plugin and model, and the MVTools plugin. The build script verifies the downloaded binary archives.

```powershell
.\tools\build.ps1
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\GlassPlayer.exe
```

<details>
<summary><strong>Build the installer and generate SHA-256 checksum files</strong></summary>

This also requires Inno Setup 6.7 and Python 3. Update the path to `ISCC.exe` to match your installation. Build artifacts are written to `dist\`.

```powershell
.\tools\build.ps1 -Iscc 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
python tools/pack.py
```

The repository includes the PTX needed for CUDA color conversion. NVRTC 12.8 and `tools/ptx.py` are only needed if you want to rebuild the PTX.

</details>

[Original Project](https://github.com/Evelynn226/GlassPlayer) · [Third-Party Components and Licenses](THIRD-PARTY.md) · [rf-gpui License](licenses/rf-gpui-Apache.txt) · [rf-glass License](licenses/rf-glass-MIT.txt)

<sub>The frame interpolation screenshot shows GlassPlayer 1.1.0. The other screenshots show version 0.3.0. All use original lake-scene footage and SDR output. A background was added to the main screenshot, and the video info card is shown as a cropped screenshot. The actual glass effect varies with your desktop and settings. These screenshots are intended to showcase the interface only.</sub>
