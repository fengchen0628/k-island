//! 中英文文案切换。移植自 xiaotang-daozai 的 `locale`（MIT）。
use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn is_english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

#[macro_export]
macro_rules! tr {
    ($chinese:literal, $english:literal $(,)?) => {
        if $crate::locale::is_english() { $english } else { $chinese }
    };
    ($chinese:literal, $english:literal; $($args:tt)*) => {
        if $crate::locale::is_english() {
            format!($english, $($args)*)
        } else {
            format!($chinese, $($args)*)
        }
    };
}
