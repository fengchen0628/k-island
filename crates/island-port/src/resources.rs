// Ported from xiaotang-daozai (MIT) — see NOTICE.
// Modified for k-island: 只保留移植模块需要的诊断日志能力，移除 Daozai 资源监控与 egui 依赖。
//! 功能诊断日志：每份最多 256KB，超出时滚动为 `.previous.log`，写入失败不影响功能。

/// 追加到 `<name>.log`，超过上限时整份滚动为 `<name>.previous.log`，两份合计不超过 2 倍上限。
fn append_rotating(directory: &std::path::Path, name: &str, limit: u64, line: &str) -> std::io::Result<()> {
    use std::io::Write;
    if line.len() as u64 > limit {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "resource record too large"));
    }
    std::fs::create_dir_all(directory)?;
    let path = directory.join(format!("{name}.log"));
    if std::fs::metadata(&path).map_or(0, |m| m.len()) + line.len() as u64 > limit {
        let previous = directory.join(format!("{name}.previous.log"));
        if previous.exists() {
            std::fs::remove_file(&previous)?;
        }
        std::fs::rename(&path, previous)?;
    }
    std::fs::OpenOptions::new().create(true).append(true).open(path)?.write_all(line.as_bytes())
}

/// 追加功能诊断日志，写入失败静默忽略。
pub fn append_log(directory: &std::path::Path, file: &str, line: &str) {
    let name = file.strip_suffix(".log").unwrap_or(file);
    let mut line: String = line.trim_end().chars().take(2048).collect();
    line.push('\n');
    let _ = append_rotating(directory, name, 256 * 1024, &line);
}
