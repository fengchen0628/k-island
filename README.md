# k-island

Windows 桌面灵动岛。骨架、插件运行时与渲染栈继承自 [nodelane-island](https://github.com/Wy2926/nodelane-island)（GPL-3.0-only），数据层与 Win32 采集移植自 [xiaotang-daozai](https://github.com/Renly1994/xiaotang-daozai)（MIT）。

> 当前状态：**P0 地基阶段**。仓库暂时只含许可文件、合并计划与示例插件；宿主源码将在上游镜像导入后落地。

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
├── docs/
│   ├── k-island-merge-plan.md   取优合并清单 + 插件接入方案
│   └── adr/0001-baseline.md     基线选型决策记录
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
