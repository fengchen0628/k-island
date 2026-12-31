//! 数据目录与原子写入。移植自 xiaotang-daozai 的 `model`（MIT）。
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// k-island 的配置目录：`%APPDATA%\k-island`，可用 `K_ISLAND_DATA_DIR` 覆盖（测试用）。
pub fn config_dir() -> PathBuf {
    std::env::var_os("K_ISLAND_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join("k-island")
        })
}

/// 先写临时文件再替换，避免写一半留下损坏的凭据或配置。
pub fn atomic_write(path: &Path, body: &[u8]) -> std::io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let (tmp, mut file) = loop {
        let mut name = path
            .file_name()
            .ok_or_else(|| std::io::Error::other("缺少文件名"))?
            .to_os_string();
        name.push(format!(
            ".{}-{}.tmp",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        let tmp = path.with_file_name(name);
        match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = file.write_all(body).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
