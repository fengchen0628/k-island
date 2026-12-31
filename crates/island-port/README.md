# island-port

从 [xiaotang-daozai](https://github.com/Renly1994/xiaotang-daozai)（MIT）移植的纯逻辑模块。

## 约定

- 不依赖 GPUI / egui，只依赖基础库，可单独编译与测试；
- 移植文件保留原实现，文件头标注 `Ported from xiaotang-daozai (MIT)`，归属见仓库根 `NOTICE`；
- 数据目录默认 `%APPDATA%\k-island`，可用 `K_ISLAND_DATA_DIR` 覆盖（测试用）。

## 当前内容

### 第一批：AI 额度

| 模块 | 说明 |
|---|---|
| `quota` | 额度聚合：`Provider` / `Account` / `Config` / `Snapshot` / `Window` 与查询服务 |
| `quota::claude` `gemini` `deepseek` `doubao` `grok` `kiro` `workbuddy` `plans` `relay` `api` `antigravity` | 各厂商额度解析与本地登录读取 |
| `quota::claude::desktop_cache` | Chromium 桌面用量缓存只读解析 |
| `locale` / `model` | `tr!` 文案宏、`config_dir` 与 `atomic_write` 的 k-island 适配 |
| `messenger::trust` | Authenticode 签名校验（WinVerifyTrust + 签名者 CN 核对） |

### 第二批：邮箱与验证码

| 模块 | 说明 |
|---|---|
| `mail` | 六类邮箱账号模型、IMAP 长连接/轮询收信、正文解析、凭据进 Windows 凭据管理器 |
| `mail_fetch` | 收信事件与正文拉取 |
| `mail_format` | 正文轻量排版（标题/段落/列表/引用/分隔线） |
| `mail_manage` | 已读切换、移动/删除/恢复等写操作 |
| `mail_privacy` | 验证码遮罩等隐私处理 |
| `mail_proxy` | 读取 Windows 系统代理配置（WinHTTP） |
| `otp` | 验证码加权打分提取（宁可漏，不可错） |
| `meeting_link` | 从邮件正文提取腾讯会议/飞书/钉钉入会链接 |

### 第三批：日历

| 模块 | 说明 |
|---|---|
| `calendar` | 飞书 / 钉钉 / iCloud / 自定义 CalDAV 与企业微信 Exchange ActiveSync 只读接入，Digest 认证、日历发现与 VEVENT 解析 |
| `local_calendar` | 本机日程草稿、读写与提醒时间计算 |
| `lunar_calendar` | 农历、节气与闰月标签 |
| `resources` | 仅保留诊断日志 `append_log`，移除 Daozai 的资源监控与 egui 依赖 |

### 第四批：天气

| 模块 | 说明 |
|---|---|
| `weather` | 城市搜索、定位/手动地点模式、七日预报、实况刷新与冷却、太阳时与日出日落进度 |
| `qweather` | 和风天气数据源、缓存与失败退避 |

## 与上游的差异（已标注 Modified for k-island）

- `doubao_login.rs`：`extern "C"` → `unsafe extern "C"`（edition 2024 要求）；
- `mail.rs`：凭据服务名 `Daozai.Mail` → `k-island.Mail`；
- `calendar.rs`：凭据服务名 `Daozai.Calendar` / `Daozai.Calendar.Tasks` → `k-island.Calendar` / `k-island.Calendar.Tasks`；
- `local_calendar.rs`：移除 `calendar_editor::Picker` 字段（UI 在 GPUI 宿主中重写）；
- `locale.rs`：补全 `Language` 与 `set()`，使农历英文测试可用；
- `weather.rs` / `qweather.rs`：`std::env::set_var` / `remove_var` 包 `unsafe` 块（edition 2024 要求），测试环境变量名改为 `K_ISLAND_DATA_DIR`；
- 环境变量统一改为 `K_ISLAND_*`（`K_ISLAND_DATA_DIR` / `K_ISLAND_TEST_*`）；
- 依赖的 `ureq`（带 `middleware`）、`imap`、`imap-proto` 为上游定制版，以 `vendor/*` 形式通过 `[patch.crates-io]` 引入。

## 测试

测试会改写环境变量与数据目录，须串行执行：

```powershell
cargo test -p island-port -- --test-threads=1
```
