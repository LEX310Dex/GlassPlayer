use super::{PathBuf, Result, SUB, VIDEO, i18n};

// The native dialog runs in a short-lived process outside GPUI's message loop.
pub fn select(path: &str, mode: &str) -> Result<Vec<PathBuf>> {
    let mut picker = rfd::FileDialog::new();
    if !path.is_empty() {
        picker = picker.set_directory(path)
    }
    let files = match mode {
        "folder" => picker
            .set_title(l!("Add Folder", "添加文件夹"))
            .pick_folders(),
        "sub" => picker
            .set_title(l!("Load Subtitles", "加载字幕"))
            .add_filter(l!("Subtitles", "字幕"), SUB)
            .pick_file()
            .map(|s| vec![s]),
        _ => picker
            .set_title(if mode == "append" {
                l!("Add Videos", "添加视频")
            } else {
                l!("Open Video", "打开视频")
            })
            .add_filter(l!("Videos", "视频"), VIDEO)
            .add_filter(l!("All Files", "所有文件"), &["*"])
            .pick_files(),
    };
    Ok(files.unwrap_or_default())
}
// Windows may hand the dialog to another program, such as a file manager that replaces it, so
// having no window of its own does not mean that the helper is stuck. It has its own process: if it
// ever does hang, the player goes on, and asking again starts a new one.
use std::{
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
pub struct Pending {
    pub id: u64,
    child: Child,
    started: Instant,
}
impl Pending {
    /// Whether this is the second click of an impatient hand, not a new request.
    pub fn fresh(&self) -> bool {
        self.started.elapsed() < Duration::from_secs(5)
    }
}
impl Drop for Pending {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
        }
    }
}
pub fn start(
    id: u64,
    path: &str,
    mode: &str,
    tx: async_channel::Sender<super::Msg>,
) -> Result<Pending> {
    let child = Command::new(std::env::current_exe()?)
        .args(["--native-picker", mode, path, i18n::code()])
        .stdout(Stdio::piped())
        .stdin(Stdio::null())
        .spawn()?;
    // Without it the dialog may come up behind the player.
    unsafe { AllowSetForegroundWindow(child.id()) };
    let mut job = Pending {
        id,
        child,
        started: Instant::now(),
    };
    let output = job.child.stdout.take().unwrap();
    std::thread::Builder::new()
        .name("picker-output".into())
        .spawn(move || {
            let result = serde_json::from_reader::<_, Result<Vec<PathBuf>, String>>(output)
                .map_err(anyhow::Error::from)
                .and_then(|v| v.map_err(anyhow::Error::msg));
            let _ = tx.try_send(super::Msg::Chosen(id, result));
        })?;
    Ok(job)
}
