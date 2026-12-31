//! 可信可执行文件校验的占位实现。
//!
//! xiaotang-daozai 的 `messenger::trust::lock_signed_executable` 依赖 WinVerifyTrust
//! 校验 Authenticode 签名并锁定文件句柄。该部分尚未移植，先返回 `None`：
//! 依赖它的官方 CLI 检测（Antigravity）会被安全地跳过，不会启动未校验的程序。
pub mod trust {
    use std::{fs::File, path::Path};

    pub fn lock_signed_executable(
        _path: &Path,
        _expected: impl FnOnce(&str) -> bool,
    ) -> Option<File> {
        None
    }
}
