# island-port

从 [xiaotang-daozai](https://github.com/Renly1994/xiaotang-daozai)（MIT）移植的纯逻辑模块。

## 约定

- 不依赖 GPUI / egui，只依赖基础库，可单独编译与测试；
- 移植文件保留原实现，文件头标注 `Ported from xiaotang-daozai (MIT)`，归属见仓库根 `NOTICE`；
- 数据目录默认 `%APPDATA%\k-island`，可用 `K_ISLAND_DATA_DIR` 覆盖（测试用）。

## 当前内容（第一批：AI 额度）

| 模块 | 说明 |
|---|---|
| `quota` | 额度聚合：`Provider` / `Account` / `Config` / `Snapshot` / `Window` 与查询服务 |
| `quota::claude` `gemini` `deepseek` `doubao` `grok` `kiro` `workbuddy` `plans` `relay` `api` `antigravity` | 各厂商额度解析与本地登录读取 |
| `quota::claude::desktop_cache` | Chromium 桌面用量缓存只读解析 |
| `locale` / `model` | `tr!` 文案宏、`config_dir` 与 `atomic_write` 的 k-island 适配 |

## 与上游的差异（已标注 Modified for k-island）

- `doubao_login.rs`：`extern "C"` → `unsafe extern "C"`（edition 2024 要求）；
- `messenger::trust::lock_signed_executable` 为占位实现，返回 `None`：Antigravity 官方 CLI 检测被安全跳过，待移植 Authenticode 校验后再启用；
- 环境变量统一改为 `K_ISLAND_*`（`K_ISLAND_DATA_DIR` / `K_ISLAND_TEST_*`）；
- 依赖的 `ureq` 为上游定制版（带 `middleware`），以 `vendor/ureq` 形式通过 `[patch.crates-io]` 引入。

## 测试

测试会改写环境变量与数据目录，须串行执行：

```powershell
cargo test -p island-port -- --test-threads=1
```
