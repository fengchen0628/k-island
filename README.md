# k-island

Windows 桌面灵动岛。骨架、插件运行时与渲染栈继承自 [nodelane-island](https://github.com/Wy2926/nodelane-island)（GPL-3.0-only），数据层与 Win32 采集移植自 [xiaotang-daozai](https://github.com/Renly1994/xiaotang-daozai)（MIT）。

> 当前状态：**P0 地基阶段**。已导入 nodelane-island 上游基线（完整提交历史，418 commits）与 k-island 脚手架（许可、NOTICE、合并计划、ADR、示例插件）。下一步：改名与品牌替换、CI 校验、`crates/island-port/` 搬运第一批数据层模块。

## 许可

k-island 以 **GPL-3.0-only** 发布。

- `LICENSE` — GPL-3.0 全文
- `NOTICE` — 来源与版权归属说明
- `LICENSES/MIT.txt` — 移植自 xiaotang-daozai 部分的 MIT 原文

来源项目与本项目的许可相互兼容（MIT 可并入 GPL-3.0），但 k-island 整体作为
nodelane-island 的衍生作品，只能按 GPL-3.0-only 分发，不可改为 MIT 或闭源。

## 目录

```
k-island/
├── LICENSE                      GPL-3.0 全文
├── NOTICE                       来源与归属
├── LICENSES/MIT.txt             移植部分的 MIT 原文
├── crates/                      宿主源码（继承自 nodelane-island）
│   ├── island-core              零依赖纯算法核心
│   ├── island-win               Windows 原生层
│   ├── island-script            Lua 插件运行时
│   ├── island-http              HTTP 模块
│   └── island                   宿主与偏好窗口
├── sdk/                         Lua 类型声明、原生 ABI 头、HLSL
├── docs/
│   ├── k-island-merge-plan.md   取优合并清单 + 插件接入方案
│   ├── adr/                     架构决策记录（含 k-island 的 0001-baseline）
│   └── ...                      上游设计文档
└── plugins/
    └── k.hello/                 最小示例插件（开发用）
```

## 快速开始（宿主导入后）

```powershell
# 初始化子模块并构建
git submodule update --init -- third_party/luajit
cargo build --release --locked -p island -p island-preferences --bin island --bin island-preferences

# 以开发模式加载示例插件（保存即热重载）
cargo run --locked -p island -- --dev-plugins plugins/k.hello

# 帧统计
cargo run --locked -p island -- --stats
```

## 插件

插件是单个 `init.lua`，由宿主提供布局与动效。示例见 `plugins/k.hello/`，
完整能力清单见 `docs/k-island-merge-plan.md` 第 2 节。

## 致谢

- [Wy2926/nodelane-island](https://github.com/Wy2926/nodelane-island)（GPL-3.0-only）
- [Renly1994/xiaotang-daozai](https://github.com/Renly1994/xiaotang-daozai)（MIT）
