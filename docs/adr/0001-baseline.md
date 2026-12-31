# ADR 0001：基线选型 —— 以 nodelane-island 为骨架

- 状态：已接受
- 日期：2026-12-31

## 背景

k-island 需要合并两个 Windows 桌面灵动岛项目的优点：

- **nodelane-island**（GPL-3.0-only）：workspace 强分层（`island-core` 零依赖、
  `island-win` 与 `island-script` 互不依赖）、GPUI + D3D11 渲染、LuaJIT 插件运行时、
  `.island` 签名包、Ed25519 更新验签、SignPath 代码签名、完整测试与自检体系。
- **xiaotang-daozai**（MIT）：功能广度（AI 额度、邮箱验证码、日历、歌词、天气、
  系统监控等）与大量可独立复用的数据层模块。

## 决策

以 nodelane-island 作为宿主骨架，xiaotang-daozai 仅作为数据层与 Win32 采集的移植来源；
UI 不搬运代码，按 GPUI 重写。

## 理由

1. **可移植性**：nodelane-island 约 2/3 的代码（`island-core` / `island-win` /
   `island-script`）不依赖 GPUI，可直接外搬；反方向则受 egui 耦合限制，可搬比例更低。
2. **许可方向**：MIT 可合法并入 GPL-3.0 项目；反向会把 MIT 项目整体变成 GPL 项目。
3. **插件模型**：nodelane-island 的 Lua 插件运行时与签名包体系更完整，适合做平台底座。

## 后果

- k-island 必须按 **GPL-3.0-only** 分发，不可改为 MIT 或闭源。
- 所有移植自 xiaotang-daozai 的文件需在头部标注 `Ported from xiaotang-daozai (MIT)`。
- 不打包、不镜像任何一方的插件目录与发行包。
- 需在 `crates/island-port/` 中隔离移植代码，该 crate 只允许依赖 `island-core` / `island-http`。
