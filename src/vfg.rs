//! The four native DLLs are independent, seekable DEFLATE entries in the
//! signed-off NVIDIA distribution. Only fetch the pinned ranges we need.
//! Never execute code from the archive or use its filenames as local paths.
use crate::Msg;
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use tao::event_loop::EventLoopProxy;
#[path = "vfg_parts.rs"]
mod manifest;
use manifest::PARTS;
const URL: &str = "https://pypi.nvidia.com/nvidia-vfx/nvidia_vfx-0.2.1.0-cp312-abi3-win_amd64.whl";
const REL: &str = "Components/VFG-1.3.1";
struct Part {
    name: &'static str,
    start: usize,
    packed: usize,
    size: usize,
    hash: &'static str,
}

fn digest(path: &Path) -> Result<String> {
    let mut f = fs::File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Ok(format!("{:x}", sha.finalize()))
}
pub fn bridge(dir: &Path) -> bool {
    dir.join("GlassVFG.dll").is_file()
        && [
            (
                "libvapoursynth.dll",
                "7085e291aa73fb60515b22fe87d0b76fa5b076cd069f2e49aebadf8b93bacb63",
            ),
            (
                "libvapoursynthfilters.dll",
                "009f9a4bfa9bb81bae1e6f9a6033731e9296dce71d1ead172a90f9635fb3713f",
            ),
        ]
        .iter()
        .all(|(f, h)| digest(&dir.join(f)).is_ok_and(|v| v == *h))
}
pub fn installed(dir: &Path) -> bool {
    let folder = dir.join(REL);
    PARTS.iter().filter(|p| p.name.ends_with(".dll")).all(|p| {
        fs::metadata(folder.join(p.name)).is_ok_and(|m| m.is_file() && m.len() == p.size as u64)
    })
}
pub fn validate(dir: &Path) -> Result<()> {
    ensure!(
        bridge(dir),
        l!(
            "Interpolation files are missing or damaged. Reinstall the player",
            "插帧接口文件缺失或损坏，请重新安装播放器"
        )
    );
    let root = dir.join(REL);
    for p in PARTS.iter().filter(|p| p.name.ends_with(".dll")) {
        ensure!(
            digest(&root.join(p.name)).is_ok_and(|h| h == p.hash),
            "{}",
            lf!(
                "VFG file missing or damaged: {}",
                "VFG 文件缺失或损坏：{}",
                p.name
            )
        );
    }
    Ok(())
}
fn unpack(part: &Part, bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        bytes.len() == part.packed,
        l!(
            "Incomplete download. Check that your network allows ranged downloads",
            "下载不完整，请检查网络是否支持分段下载"
        )
    );
    let data = miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, part.size)
        .map_err(|_| anyhow::anyhow!(lf!("Could not extract {}", "无法解压 {}", part.name)))?;
    ensure!(
        data.len() == part.size && format!("{:x}", Sha256::digest(&data)) == part.hash,
        "{}",
        lf!("{} failed verification", "{} 校验失败", part.name)
    );
    Ok(data)
}
fn fetch(dir: &Path, cancel: &AtomicBool, progress: impl Fn(u64, u64)) -> Result<()> {
    ensure!(
        bridge(dir),
        l!(
            "Native files are missing. Repair the installation",
            "缺少原生接口文件，请修复安装"
        )
    );
    let dest = dir.join(REL);
    let parent = dest.parent().unwrap();
    fs::create_dir_all(parent).context(l!(
        "Can't write to the program folder. Install somewhere your account can write",
        "无法写入程序目录，请选择当前账户可写的安装路径"
    ))?;
    let tmp = tempfile::Builder::new()
        .prefix(".vfg-")
        .tempdir_in(parent)?;
    let total = PARTS.iter().map(|p| p.packed as u64).sum();
    let mut done = 0;
    let archive = tmp.path().join("part.bin");
    let curl = PathBuf::from(std::env::var_os("SystemRoot").context(l!(
        "Windows system folder not found",
        "缺少 Windows 系统目录"
    ))?)
    .join("System32/curl.exe");
    for part in PARTS {
        if cancel.load(Ordering::Relaxed) {
            bail!(l!("Cancelled", "已取消"))
        }
        let mut child = Command::new(&curl)
            .args([
                "--disable",
                "--fail",
                "--silent",
                "--location",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--connect-timeout",
                "15",
                "--max-time",
                "900",
                "--retry",
                "2",
                "--speed-time",
                "45",
                "--speed-limit",
                "1024",
                "--max-filesize",
                &part.packed.to_string(),
                "--range",
                &format!("{}-{}", part.start, part.start + part.packed - 1),
                "--output",
            ])
            .arg(&archive)
            .arg(URL)
            .creation_flags(0x08000000)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context(l!(
                "Could not start Windows curl for the download",
                "无法启动 Windows curl 下载组件"
            ))?;
        loop {
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                bail!(l!("Cancelled", "已取消"))
            }
            if let Some(status) = child.try_wait()? {
                ensure!(
                    status.success(),
                    "{}",
                    lf!(
                        "NVIDIA download failed (curl {}). Check your network and ranged download support",
                        "NVIDIA 下载失败（curl {}），请检查网络和分段下载支持",
                        status.code().unwrap_or(-1)
                    )
                );
                break;
            }
            progress(
                done + fs::metadata(&archive)
                    .map(|m| m.len().min(part.packed as u64))
                    .unwrap_or(0),
                total,
            );
            thread::sleep(Duration::from_millis(180));
        }
        let data = unpack(part, &fs::read(&archive)?)?;
        fs::write(tmp.path().join(part.name), data)?;
        fs::remove_file(&archive)?;
        done += part.packed as u64;
        progress(done, total);
    }
    if cancel.load(Ordering::Relaxed) {
        bail!(l!("Cancelled", "已取消"))
    }
    if dest.exists() {
        // Repairs are restricted to known files. Preserve any unrelated files.
        for p in PARTS {
            let path = dest.join(p.name);
            if !path.exists() || digest(&path)? != p.hash {
                fs::rename(tmp.path().join(p.name), path).context(l!(
                    "Components are in use. Restart the player, then repair",
                    "组件正在使用，请重启播放器后修复"
                ))?;
            }
        }
    } else {
        fs::rename(tmp.path(), dest)?;
    }
    validate(dir)
}
pub struct Download {
    cancel: Arc<AtomicBool>,
    job: Option<thread::JoinHandle<()>>,
}
impl Download {
    pub fn start(dir: PathBuf, proxy: EventLoopProxy<Msg>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let job = thread::spawn(move || {
            let result = fetch(&dir, &stop, |done, total| {
                let _ = proxy.send_event(Msg::Send(
                    json!({"event":"vfgProgress","done":done,"total":total}),
                ));
            });
            let _=proxy.send_event(Msg::Send(json!({"event":"vfgDone","ok":result.is_ok(),"text":result.err().map(|e|format!("{e:#}"))})));
        });
        Self {
            cancel,
            job: Some(job),
        }
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Drop for Download {
    fn drop(&mut self) {
        self.cancel();
        if let Some(j) = self.job.take() {
            let _ = j.join();
        }
    }
}
pub fn uninstall(dir: &Path) {
    let root = dir.join(REL);
    if root.is_symlink() || root.parent().unwrap().is_symlink() {
        return;
    }
    for p in PARTS {
        let path = root.join(p.name);
        if digest(&path).is_ok_and(|v| v == p.hash) {
            let _ = fs::remove_file(path);
        }
    }
    let _ = fs::remove_dir(&root);
    let _ = fs::remove_dir(root.parent().unwrap());
}
pub fn max_factor(engine: &str) -> i64 {
    if engine == "vfg" { 8 } else { 4 }
}
// Bound the processing resolution independently of the requested multiplier.
pub fn quality_cap(value: &serde_json::Value) -> i64 {
    value
        .as_i64()
        .filter(|n| matches!(n, 960 | 1280 | 1920))
        .unwrap_or(1280)
}
pub fn engine_quality(p: &serde_json::Value) -> Option<i64> {
    match p["interpolator"].as_str()? {
        "rife" => Some(quality_cap(&p["rifeQuality"])),
        "mvtools" => Some(quality_cap(&p["mvtoolsQuality"])),
        _ => None,
    }
}
pub fn factor(p: &serde_json::Value) -> i64 {
    let engine = p["interpolator"].as_str().unwrap_or("vfg");
    match p["multiple"].as_i64().unwrap_or(2) {
        n @ (-1 | 0) => n,
        n => n.clamp(2, max_factor(engine)),
    }
}
// Load just the local bridge before mpv starts scheduling its first batch.
// CUDA and the model remain lazy. Keep one reference for the process lifetime.
pub fn prepare(dir: &Path, engine: &str) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::*;
    if engine == "mvtools" {
        ensure!(
            bridge(dir),
            l!(
                "Interpolation files are damaged. Repair the installation",
                "插帧接口损坏，请修复安装"
            )
        );
        ensure!(
            digest(&dir.join("Components/mvtools-29/mvtools.dll")).is_ok_and(
                |h| h == "8b012d77d0f897d4d586c81880749f81e11a2dbb6f3bd6b798d3ae15628340b3"
            ),
            l!(
                "MVTools is missing or damaged. Repair the installation",
                "MVTools 组件缺失或损坏，请修复安装"
            )
        );
    } else if engine == "rife" {
        ensure!(
            bridge(dir),
            l!(
                "Interpolation files are damaged. Repair the installation",
                "插帧接口损坏，请修复安装"
            )
        );
        for (name, hash) in [
            (
                "rife.dll",
                "36a25b471be88e6f915320c818022dc8657dd9beac22a8c3158bd7f4260cc410",
            ),
            (
                "flownet.bin",
                "792da5d62937199886bf8bb781ab8e0eddf663854d57e4a43cd7b32e4e81b29b",
            ),
            (
                "flownet.param",
                "091119e19a5891a5477de8f90b3c9e979baece5ee57c27d4e4138a6cc2552cc3",
            ),
        ] {
            ensure!(
                digest(&dir.join("Components/rife-v4.22-lite").join(name)).is_ok_and(|v| v == hash),
                l!(
                    "RIFE is missing or damaged. Repair the installation",
                    "RIFE 组件缺失或损坏，请修复安装"
                )
            );
        }
    } else {
        validate(dir)?;
    }
    if export(c"glassVfgBudget").is_none() {
        let path = dir.join("GlassVFG.dll");
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let module = unsafe {
            LoadLibraryExW(
                wide.as_ptr(),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        ensure!(
            !module.is_null() && export(c"glassVfgBudget").is_some(),
            l!(
                "Interpolation version mismatch. Repair the installation",
                "插帧接口版本不匹配，请修复安装"
            )
        );
    }
    Ok(())
}
// The mpv bridge remains loaded for the life of the process. Looking up an
// existing module lets the UI report an actual generated frame, not a preference.
fn export(name: &std::ffi::CStr) -> windows_sys::Win32::Foundation::FARPROC {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    unsafe {
        let module = GetModuleHandleW(windows_sys::w!("GlassVFG.dll"));
        if module.is_null() {
            None
        } else {
            GetProcAddress(module, name.as_ptr().cast())
        }
    }
}
pub fn backdrop(buffer: &mut [u8]) -> bool {
    if let Some(f) = export(c"glassVfgBackdrop") {
        let copy: unsafe extern "C" fn(*mut u8, usize) -> i32 = unsafe { std::mem::transmute(f) };
        let ptr = if buffer.is_empty() {
            std::ptr::null_mut()
        } else {
            buffer.as_mut_ptr()
        };
        unsafe { copy(ptr, buffer.len()) != 0 }
    } else {
        false
    }
}
pub fn release() {
    if let Some(f) = export(c"glassVfgRelease") {
        let free: unsafe extern "C" fn() = unsafe { std::mem::transmute(f) };
        unsafe { free() }
    }
}
pub fn seeking(on: bool) {
    if let Some(f) = export(c"glassVfgSeeking") {
        let set: unsafe extern "C" fn(i32) = unsafe { std::mem::transmute(f) };
        unsafe { set(on as i32) }
    }
}
pub fn status() -> i32 {
    if let Some(f) = export(c"glassVfgActive") {
        let status: unsafe extern "C" fn() -> i32 = unsafe { std::mem::transmute(f) };
        unsafe { status() }
    } else {
        0
    }
}

// Control the number of intermediate frames, never the speed or timing of
// original frames. One unit is 1/1000 of an extra frame per source interval.
#[derive(Default)]
pub struct Pacing {
    speed: f64,
    limit: i32,
    previous: u64,
    extra: i32,
    pressure: u8,
    cooldown: u8,
    stable: u16,
}
// 4K can exhaust memory bandwidth long before the display's refresh limit.
// Reserve time for rendering, and choose a repeatable pattern of <= 8 pairs.
pub fn uhd_limit(fps: f64, speed: f64) -> i32 {
    if speed <= 1. || fps <= 0. || !fps.is_finite() {
        return 7000;
    }
    (((75. / (fps * speed) - 1.) * 8. + 0.001).floor() as i32).clamp(0, 56) * 125
}
// RIFE runs one inference per intermediate frame. Limit both Vulkan work
// and the number of frames being copied back and presented at the target speed.
pub fn rife_limit(fps: f64, speed: f64, uhd: bool, long_side: u32) -> i32 {
    let rate = fps * speed;
    if !rate.is_finite() || rate <= 0. {
        return 1000;
    }
    let (output, generated): (f64, f64) = if uhd { (75., 37.5) } else { (100., 50.) };
    // Full HD inference costs ~2.25 times as many pixels as 720p.
    // Start automatic mode conservatively instead of queuing a burst of
    // frames before the first feedback sample. Fixed factors bypass this.
    let generated = if long_side > 1280 {
        generated.min(30.)
    } else {
        generated
    };
    let extra = generated.min(output - rate) / rate;
    // Above 2x use only whole multipliers. The native graph can switch from
    // any configured multiplier to an exact midpoint without reloading RIFE.
    if extra >= 1. {
        ((extra + 0.001).floor() as i32).min(7) * 1000
    } else {
        ((extra * 8. + 0.001).floor() as i32).max(0) * 125
    }
}
impl Pacing {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn current(&self, full: i32) -> i32 {
        if self.speed == 0. {
            full
        } else {
            self.extra.min(full)
        }
    }

    pub fn update(&mut self, full: i32, speed: f64, drops: u64, lag: f64, rife: bool) -> i32 {
        if self.speed != speed || self.limit != full || self.previous > drops {
            *self = Self {
                speed,
                limit: full,
                previous: drops,
                extra: full,
                ..Self::default()
            };
        }
        let lost = drops - self.previous;
        self.previous = drops;
        if !rife && speed <= 1.0 {
            return full;
        }
        // Each sample spans about 120 ms. Ignore isolated late frames and
        // allow the already queued frames to drain after each adjustment.
        if self.cooldown > 0 {
            self.cooldown -= 1;
        } else if lost >= 2 || lag > 0.040 {
            self.stable = 0;
            self.pressure += 1;
            if self.pressure >= 2 || lag > 0.12 {
                self.extra = match self.extra {
                    2001.. if rife => 2000,
                    1001.. => 1000,
                    751.. => 500,
                    376.. => 250,
                    _ => 0,
                };
                self.pressure = 0;
                self.cooldown = 5;
            }
        } else {
            self.pressure = 0;
            if self.extra < full {
                self.stable += 1;
                if self.stable >= 96 {
                    self.extra = if rife && self.extra >= 1000 {
                        (self.extra + 1000).min(full)
                    } else {
                        (self.extra + 125).min(full)
                    };
                    self.stable = 0;
                }
            }
        }
        self.extra
    }
}
pub fn set_budget(extra: i32) {
    if let Some(f) = export(c"glassVfgBudget") {
        let set: unsafe extern "C" fn(i32) = unsafe { std::mem::transmute(f) };
        unsafe { set(extra) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uhd_budget_keeps_source_cadence_and_respects_speed() {
        assert_eq!(uhd_limit(24., 1.), 7000);
        assert_eq!(uhd_limit(0., 1.5), 7000);
        assert_eq!(uhd_limit(23.976, 1.5), 1000);
        assert_eq!(uhd_limit(25., 1.5), 1000);
        assert_eq!(uhd_limit(23.976, 2.), 500);
        assert_eq!(uhd_limit(60., 2.), 0);
    }
    #[test]
    fn vfg_preserves_full_rate_until_sustained_pressure() {
        let mut p = Pacing::default();
        assert_eq!(p.update(1000, 1.5, 0, 0., false), 1000);
        assert_eq!(p.update(1000, 1.5, 3, 0., false), 1000);
        assert_eq!(p.update(1000, 1.5, 3, 0., false), 1000);
        assert_eq!(p.update(1000, 1.5, 7, 0., false), 1000);
        assert_eq!(p.update(1000, 1.5, 10, 0., false), 500);
        for _ in 0..101 {
            p.update(1000, 1.5, 10, 0., false);
        }
        assert_eq!(p.extra, 625);
        assert_eq!(p.update(1000, 1., 12, 0.2, false), 1000);
        assert_eq!(p.update(1000, 1.5, 12, 0., false), 1000);
    }
    #[test]
    fn rife_budgets_synthesis_and_reacts_even_at_normal_speed() {
        assert_eq!(rife_limit(23.976, 1.5, false, 1280), 1000);
        assert_eq!(rife_limit(24., 2., false, 960), 1000);
        assert_eq!(rife_limit(25., 1.5, true, 1280), 1000);
        assert_eq!(rife_limit(25., 2., true, 1280), 500);
        assert_eq!(rife_limit(60., 1., true, 1280), 250);
        assert_eq!(rife_limit(60., 2., true, 1280), 0);
        assert_eq!(rife_limit(24., 1., false, 1920), 1000);
        assert_eq!(rife_limit(24., 1., false, 1280), 2000);
        let mut p = Pacing::default();
        assert_eq!(p.update(1000, 1., 0, 0., true), 1000);
        assert_eq!(p.update(1000, 1., 2, 0., true), 1000);
        assert_eq!(p.update(1000, 1., 5, 0.05, true), 500);
        for _ in 0..101 {
            p.update(1000, 1., 5, 0., true);
        }
        assert_eq!(p.extra, 625);
    }
    #[test]
    fn reject_corrupt_or_short_components() {
        let p = Part {
            name: "a",
            size: 3,
            packed: 5,
            start: 0,
            hash: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        };
        assert_eq!(unpack(&p, &[75, 76, 74, 6, 0]).unwrap(), b"abc");
        assert!(unpack(&p, &[75, 76, 74, 5, 0]).is_err());
        assert!(unpack(&p, &[1]).is_err());
    }
    #[test]
    fn only_expected_ranges() {
        assert_eq!(PARTS.iter().filter(|p| p.name.ends_with(".dll")).count(), 4);
        for pair in PARTS.windows(2) {
            assert!(pair[0].start + pair[0].packed <= pair[1].start)
        }
        assert!(PARTS.iter().map(|p| p.packed).sum::<usize>() < 180 * 1024 * 1024);
    }
}

fn recommended(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.split_once("RTX ").is_some_and(|(_, rest)| {
        let digits = rest
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap_or("");
        digits.len() == 4 && (digits.starts_with("40") || digits.starts_with("50"))
    })
}
pub fn preferred() -> &'static str {
    use windows_sys::Win32::Graphics::Gdi::*;
    static GPU: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    GPU.get_or_init(|| {
        let mut d = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        for index in 0..64 {
            if unsafe { EnumDisplayDevicesW(std::ptr::null(), index, &mut d, 0) } == 0 {
                break;
            }
            if recommended(&String::from_utf16_lossy(&d.DeviceString)) {
                return "vfg";
            }
        }
        "rife"
    })
}
#[test]
fn gpu_recommendations() {
    assert!(recommended("NVIDIA GeForce RTX 4070 Ti SUPER"));
    assert!(recommended("NVIDIA GeForce RTX 5090 Laptop GPU"));
    assert!(!recommended("NVIDIA GeForce RTX 3090"));
    assert!(!recommended("AMD Radeon RX 7900 XTX"));
}
