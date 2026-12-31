//! The pop-out: the same window, small, without its bars and above all others.
use super::*;
use windows_sys::Win32::{
    Foundation::{POINT, RECT},
    Graphics::Gdi::*,
    UI::HiDpi::GetDpiForWindow,
};

/// The longer side of the video, and the smallest window, in logical pixels.
const LONG: f32 = 480.;
const SMALLEST: (usize, usize) = (240, 135);
/// GPUI reads its minimum size from here when a window has it.
const MIN_SIZE: windows_sys::core::PCWSTR = windows_sys::w!("rustyfiles.MinSize");

/// Where the window was before, to go back to.
pub struct Mini {
    rect: RECT,
    maximized: bool,
    /// The rectangle is that of the content, without the invisible border around the window.
    content: bool,
}

/// How much larger the window is than its content.
unsafe fn border(hw: windows_sys::Win32::Foundation::HWND) -> (i32, i32) {
    let (mut outer, mut inner) = (RECT::default(), RECT::default());
    unsafe {
        GetWindowRect(hw, &mut outer);
        GetClientRect(hw, &mut inner);
    }
    (
        outer.right - outer.left - inner.right,
        outer.bottom - outer.top - inner.bottom,
    )
}

/// The size of the pop-out for a video with this shape.
pub fn fit(width: f64, height: f64) -> (f32, f32) {
    let aspect = if width > 0. && height > 0. {
        (width / height) as f32
    } else {
        16. / 9.
    };
    let (w, h) = if aspect >= 1. {
        (LONG, LONG / aspect)
    } else {
        (LONG * aspect, LONG)
    };
    (w.max(SMALLEST.0 as f32), h.max(SMALLEST.1 as f32))
}

// The window is moved from a thread of its own: a size that changes in the middle of an update
// would call back into it.
pub fn enter(
    hwnd: isize,
    (w, h): (f32, f32),
    last: Option<RECT>,
    before_fullscreen: Option<&Value>,
) -> Mini {
    let mut mini = Mini {
        rect: RECT::default(),
        maximized: false,
        content: before_fullscreen.is_some(),
    };
    let dpi = unsafe { GetDpiForWindow(hwnd as _) } as f32 / 96.;
    if let Some(v) = before_fullscreen {
        let (x, y) = (num(v, "x") as i32, num(v, "y") as i32);
        mini.rect = RECT {
            left: x,
            top: y,
            right: x + (num(v, "width").max(680.) as f32 * dpi) as i32,
            bottom: y + (num(v, "height").max(450.) as f32 * dpi) as i32,
        };
        mini.maximized = v["maximized"] == true;
    } else {
        unsafe {
            let mut place = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            mini.maximized = IsZoomed(hwnd as _) != 0;
            if !mini.maximized || GetWindowPlacement(hwnd as _, &mut place) == 0 {
                GetWindowRect(hwnd as _, &mut mini.rect);
            } else {
                mini.rect = place.rcNormalPosition;
            }
        }
    }
    let wait = before_fullscreen.is_some();
    thread::spawn(move || unsafe {
        if wait {
            // Leaving fullscreen puts the window back first.
            thread::sleep(Duration::from_millis(350));
        }
        let hw = hwnd as _;
        SetPropW(hw, MIN_SIZE, (SMALLEST.0 << 16 | SMALLEST.1) as _);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromWindow(hw, MONITOR_DEFAULTTONEAREST), &mut info);
        if IsZoomed(hw) != 0 {
            ShowWindow(hw, SW_RESTORE);
        }
        // Back to where it was left, if that screen is still there.
        let place = last.filter(|r| {
            let middle = POINT {
                x: (r.left + r.right) / 2,
                y: (r.top + r.bottom) / 2,
            };
            !MonitorFromPoint(middle, MONITOR_DEFAULTTONULL).is_null()
        });
        let (dx, dy) = border(hw);
        let (w, h) = ((w * dpi) as i32 + dx, (h * dpi) as i32 + dy);
        let gap = (20. * dpi) as i32;
        let (right, bottom) = place
            .map_or((info.rcWork.right - gap, info.rcWork.bottom - gap), |r| {
                (r.right, r.bottom)
            });
        SetWindowPos(hw, HWND_TOPMOST, right - w, bottom - h, w, h, 0);
    });
    mini
}

/// Gives the window its size back, and tells where the pop-out was.
pub fn leave(hwnd: isize, mini: Mini, pinned: bool) -> RECT {
    let mut last = RECT::default();
    unsafe { GetWindowRect(hwnd as _, &mut last) };
    thread::spawn(move || unsafe {
        let hw = hwnd as _;
        RemovePropW(hw, MIN_SIZE);
        if IsZoomed(hw) != 0 {
            ShowWindow(hw, SW_RESTORE);
        }
        let mut r = mini.rect;
        if mini.content {
            let (dx, dy) = border(hw);
            r.right += dx;
            r.bottom += dy;
        }
        let level = if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST };
        SetWindowPos(
            hw,
            level,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            0,
        );
        if mini.maximized {
            ShowWindow(hw, SW_MAXIMIZE);
        }
    });
    last
}

#[test]
fn the_window_has_the_shape_of_the_video() {
    assert_eq!(fit(1920., 1080.), (480., 270.));
    assert_eq!(fit(0., 0.), (480., 270.));
    assert_eq!(fit(1080., 1920.), (270., 480.));
    // Very wide or narrow ones stay large enough for the buttons.
    assert_eq!(fit(4000., 400.), (480., 135.));
    assert_eq!(fit(400., 4000.), (240., 480.));
}
