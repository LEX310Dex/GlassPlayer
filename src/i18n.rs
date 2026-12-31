//! The two languages of the interface. Both texts stand where they are used, so neither can be
//! missing: `l!` picks one, `lf!` also fills in its values.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static CHINESE: AtomicBool = AtomicBool::new(false);

pub fn chinese() -> bool {
    CHINESE.load(Relaxed)
}

/// `en`, `zh`, or anything else for the language of Windows.
pub fn set(language: &str) {
    let chinese = match language {
        "en" => false,
        "zh" => true,
        _ => {
            const PRIMARY: u16 = 0x3ff;
            const LANG_CHINESE: u16 = 0x04;
            let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
            id & PRIMARY == LANG_CHINESE
        }
    };
    CHINESE.store(chinese, Relaxed)
}

pub fn code() -> &'static str {
    if chinese() { "zh" } else { "en" }
}

macro_rules! l {
    ($en:literal, $zh:literal) => {
        if crate::i18n::chinese() { $zh } else { $en }
    };
}
macro_rules! lf {
    ($en:literal, $zh:literal $(, $arg:expr)* $(,)?) => {
        if crate::i18n::chinese() {
            format!($zh $(, $arg)*)
        } else {
            format!($en $(, $arg)*)
        }
    };
}
