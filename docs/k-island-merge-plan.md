# k-island 取优合并清单 + 插件接入方案

> 目标仓库：`fengchen0628/k-island`
> 许可基线：**GPL-3.0-only**（因继承 nodelane-island 代码，不可改为 MIT/闭源）
> 合并策略：**NodeLane 出骨架与插件平台，Daozai 出数据层与 Win32 采集**；UI 全部按 GPUI 重写。

---

## 0. 三条红线

1. 不把任何 egui 相关代码搬进 k-island（`*_ui.rs`、`paint.rs`、`app.rs` 等一律不搬，只按视觉规格重写）。
2. 不打包、不镜像任何一方的插件（两个插件仓均无顶层 LICENSE，版权归各作者）。
3. 不修改、不替换 NodeLane 的 GPL 协议与版权声明；k-island 根许可只能是 GPL-3.0-only。

---

## 1. 功能合并清单

### P0 地基（1 周内，必须先完成）

| # | 事项 | 来源 | 动作 | 规模 |
|---|---|---|---|---|
| 0.1 | 建仓与改名 | NodeLane | `git clone --mirror` → 推到 `fengchen0628/k-island`，全局替换 `island` 品牌字样、图标、`island.exe`→`k-island.exe` | S |
| 0.2 | 许可合规文件 | 双方 | 根 `LICENSE`=GPL-3.0 全文；`LICENSES/MIT.txt` 放 Daozai MIT 原文；`NOTICE` 写明两处来源 | S |
| 0.3 | 构建跑通 | NodeLane | `git submodule update --init -- third_party/luajit`；`cargo build --release --locked`；`cargo test --workspace` 全绿 | S |
| 0.4 | CI 与自检 | NodeLane | 保留 fmt / clippy -D warnings / `--self-test --idle-seconds 600` / 静止零帧回归 | S |
| 0.5 | 新增搬运 crate | 自建 | `crates/island-port/`，专门放从 Daozai 搬来的纯逻辑模块，**只允许依赖 island-core / island-http**，禁止依赖 GPUI | S |

### P1 数据层搬运（可整段复制，改接口即可，约 1.9 MB 源码）

| # | 模块 | Daozai 源文件 | 改造点 | 规模 |
|---|---|---|---|---|
| 1.1 | AI 额度（13 家） | `quota.rs` `api_quota.rs` `plan_quota.rs` `relay_quota.rs` `claude_quota.rs` `gemini_quota.rs` `grok_quota.rs` `kiro_quota.rs` `doubao_quota.rs` `deepseek_quota.rs` `workbuddy_quota.rs` `relay_script.rs` | 去掉 egui；HTTP 改走 `island-http`；凭据读取改接 k-island 凭据库；输出改成纯数据结构（`Vec<QuotaItem>`） | L |
| 1.2 | 邮箱与验证码 | `mail.rs` `mail_fetch.rs` `mail_format.rs` `mail_manage.rs` `mail_privacy.rs` `mail_proxy.rs` `otp.rs` | IMAP 会话保持；DPAPI/凭据管理器沿用；UI 回调改成事件 | L |
| 1.3 | 日历与日程 | `calendar.rs` `calendar/` `local_calendar.rs` `lunar_calendar.rs` `meeting_link.rs` | 解析层直搬；CalDAV / Exchange ActiveSync 客户端保留；`.ics` 导入保留 | L |
| 1.4 | 音乐与歌词 | `lyrics.rs` `lyrics_style.rs` `netease_timeline.rs` `netease_playback.rs` `kugou_*.rs` `kuwo.rs` `bodian.rs` `apple_music.rs` `music_compat.rs` `cover_search.rs` | 纯解析与匹配可搬；SMTC 采集放 P2 | M |
| 1.5 | 天气 | `weather.rs` `qweather.rs` | 解析与缓存可搬；Open-Meteo / 和风双源保留 | S |
| 1.6 | 农历 / 时区 / 文本 | `lunar_calendar.rs` `timezones.rs` `rtl_text.rs` `timezone_cities.tsv` | 纯函数，原样搬 | S |
| 1.7 | 凭据与加密 | `native_auth.rs` `mail_privacy.rs` 中 DPAPI 相关 | 统一收口到 k-island 的凭据模块 | S |

### P2 Win32 采集层（能搬函数体，必须事件化）

| # | 模块 | Daozai 源文件 | 改造点 | 规模 |
|---|---|---|---|---|
| 2.1 | SMTC 媒体会话 | `smtc.rs` `music_volume.rs` `player_seek.rs` | 每帧轮询 → 事件回调 / 定时器；接入 `island-win` 事件循环 | L |
| 2.2 | 蓝牙 / 2.4G 电量 | `bt.rs` `bt/` | 改事件驱动；电量变化才发消息 | M |
| 2.3 | 任务栏闪动 / 未读 | `message_light.rs` `messenger/` `wechat.rs` | 改事件驱动，保留「只看闪动、不读正文」的隐私边界 | M |
| 2.4 | 剪贴板历史 | `clipboard.rs` | 挂 `WM_CLIPBOARDUPDATE`，敏感内容不记录 | S |
| 2.5 | 系统性能 | `performance/` `system.rs` | 定时采样器，避免每帧轮询 | M |
| 2.6 | 托盘 / 多屏 / 避让 | `tray.rs` `avoidance.rs` `display_layout.rs` `window_bounds.rs` `follow_display.rs` | 接 `island-win` 现有窗口与摆放系统 | M |
| 2.7 | 触摸手势 | `touch.rs` | 状态机可搬（单指轻点/上滑/左右滑），输入源接 GPUI | M |

### P3 插件运行时融合（可选，第二阶段再评估）

| # | 事项 | 来源 | 改造点 | 规模 |
|---|---|---|---|---|
| 3.1 | Lua 插件 | NodeLane `island-script` | 零改造，直接继承 | S |
| 3.2 | Daozai JS 插件兼容 | `plugin_*.rs` + rquickjs | 抽 `island-js` crate；新增 canvas 组件；capability 映射 | XL |

### P4 UI 重写（GPUI，不可搬代码，只搬规格）

| # | 模块 | Daozai 源文件（仅参考规格） | 规模 |
|---|---|---|---|
| 4.1 | 皮肤 / 毛玻璃 / 液态玻璃 | `paint.rs` `skin_paint.rs` `glass.rs` `fluid.rs` `layered.rs` `backdrop.rs` `composition.rs` | XL |
| 4.2 | 页面 / 工作台 / 设置 | `pages.rs` `extras.rs` `app.rs` `settings_*.rs` `resident_*.rs` | XL |
| 4.3 | 动画 / 动效 | `anim.rs` `animated_skin.rs` `hover_navigation.rs` `oled_shift.rs` | L |
| 4.4 | 宠物与表情 | `pet.rs` `pet/` `pet_expressions.rs` | M |

### 明确不搬的清单

- 所有 `*_ui.rs`、`*_ui_tests.rs`、`ui_tests.rs`（1.03 MB，egui 上下文驱动，零复用）
- `paint.rs` `skin_paint.rs` `theme.rs` `glass.rs` `anim.rs` `pages.rs` `app.rs` `extras.rs` `main.rs` `model.rs` `settings_*.rs`
- `plugin_canvas_ui.rs` `plugin_status_ui.rs` `plugin_notice_ui.rs`（画布/页面渲染全在 egui 里）
- 两边的 `plugin.json` 目录、`packages/*.island`、`catalog.json`（版权归各作者）

### 每批搬运的验收标准

1. `cargo fmt --check` / `cargo clippy --workspace -- -D warnings` / `cargo test --workspace` 全绿；
2. 新模块不引入 egui、不引入 GPUI，只允许 `island-core` / `island-http`；
3. 静止零帧回归：`--self-test --idle-seconds 600` 仍通过（P2 尤其要看这条）；
4. 每个被搬文件头加一行 `// Ported from xiaotang-daozai (MIT) — see NOTICE`。

---

## 2. 插件在 k-island 上怎么用

### 2.1 运行时：直接继承 NodeLane 的 Lua 插件体系

k-island 内置 `island-script`（LuaJIT 2.1 / mlua），插件就是**一个 `.lua` 文件**，布局与动效由宿主负责。不需要额外改造，P0 建仓后即可用。

### 2.2 插件目录形态

```
plugins/<id>/
├── init.lua        # 入口，文件头带 ==IslandPlugin== 元数据
├── build.json      # 构建清单
├── assets/         # 图标等资源
└── store/          # 商店资料（截图、简介）
```

### 2.3 最小可运行插件

```lua
--[[
==IslandPlugin==
@id k.hello
@name 你好
@version 0.1.0
@api 1
==/IslandPlugin==
==Settings==
[message]
type = "text"
label = "显示文字"
default = "你好，k-island"
==/Settings==
==Channels==
[default]
kind = "activity"
label = "当前状态"
resident = "always"
==/Channels==
]]
local function view(state)
  local text = island.ui.text(state.message, { key = "message" })
  return { compact = { trailing = text }, expanded = { size = "s", center = text } }
end

local act = island.activity { state = { message = island.settings.message }, view = view }
island.on("settings", function(s) act:set { message = s.message } end)

island.preview(function(req)
  if req.kind == "activity" and req.channel == "default" then
    return { view = view(act.state) }
  end
end)
```

### 2.4 开发与热重载

```powershell
# 开发模式：直接指向插件目录，保存即热重载（仅 Debug 或启用 dev-tools 构建）
cargo run --locked -p island -- --dev-plugins plugins/k.hello

# 帧统计
cargo run --locked -p island -- --stats
```

### 2.5 打包与安装

1. 打包：用 `island-cli`（具体子命令见 `island-cli --help`）把插件目录打成 `<id>-<版本>.island`；
2. 安装三条路：拖 `.island` 到岛上 / 商店内安装 / 手动解压到 `%APPDATA%\k-island\plugins\<id>\`；
3. 签名：`.island` 包签名由开发者平台签发，k-island 自建商店需要**自己的 Ed25519 密钥体系**，不要复用 NodeLane 的官方签名与商店品牌。

### 2.6 插件能力（宿主提供）

| 能力 | 入口 | 说明 |
|---|---|---|
| 持久化 | `island.storage` | 按插件 ID 分库的 SQLite，批量原子写 |
| 网络 | `island.http` | 内置 libcurl，统一代理/超时/取消 |
| 通知监听 | `island.notifications.watch` | 订阅系统通知变化，可限定应用范围 |
| 设置 | `island.settings` | 由文件头 `==Settings==` 声明，宿主渲染表单 |
| UI | `island.ui.*` | 声明式 view 树（text / 图片 / 按钮 / 分页 / 模板图） |
| 生命周期 | `island.activity` `island.on` `island.preview` | 状态、设置变更、预览复用 |

版本协商：文件头写 `@api 1` 与 `@min_host x.y.z`，低版本宿主拒绝加载并提示。

### 2.7 若要兼容 Daozai 的 JS 插件（P3，可选）

- 内嵌 `rquickjs`（MIT），把 Daozai 的 capability 映射到 k-island 能力：
  - `settings` → `island.settings`
  - `storage` → `island.storage`
  - `timer` → 宿主定时器
  - `card` → `activity` 的 compact/expanded 文本视图（可覆盖大部分简单插件）
  - `status.canvas` / `statusLayout.canvasFields` → **k-island 当前没有像素矩形画布**，需要新增一个 canvas 组件（GPUI 自绘 + 命中测试 + 滚动），这是整个兼容层的主要成本
- 预计覆盖 Daozai 插件中 60–80% 的简单 `card` 类；带自定义画布、`status.page`、`island.pinned` 的插件无法自动兼容。
- **建议：第一阶段不做**，先把 Lua 插件跑顺、把自有功能做扎实。

### 2.8 插件仓库策略

- 新建 `fengchen0628/k-plugins` 作为 k-island 的插件市场仓，参考 `catalog.json` + 版本包 + 签名索引的结构自建；
- **不复制** 两个现有插件仓的目录、包与索引；用户想要旧插件，只能自行前往原仓库下载安装，k-island 不内置、不镜像、不代发。

---

## 3. 里程碑建议

| 阶段 | 内容 | 出口标准 |
|---|---|---|
| M0 | P0 地基 | k-island 能编译、能跑、CI 绿、许可文件齐 |
| M1 | P1 全部 + P2 的 2.4 / 2.5 | 首批 6 类数据能力可被插件与 UI 调用 |
| M2 | P2 剩余（SMTC / 蓝牙 / 未读 / 触摸） | 静止零帧自检通过 |
| M3 | P4 核心皮肤与页面 | 可用版本 v0.1 |
| M4 | P3（可选） | 决定是否做 JS 兼容层 |
