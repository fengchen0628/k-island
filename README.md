# k-island

Windows 桌面灵动岛。骨架、插件运行时与渲染栈继承自 [nodelane-island](https://github.com/Wy2926/nodelane-island)（GPL-3.0-only），数据层与 Win32 采集移植自 [xiaotang-daozai](https://github.com/Renly1994/xiaotang-daozai)（MIT）。

> 当前状态：**P1 移植阶段**。已完成 P0 品牌与二进制改名、切断上游更新/插件商店源；`crates/island-port/` 已移植 AI 额度、邮箱验证码、日历与天气模块（453 个测试通过）。云端 Windows 构建见 `.github/workflows/cloud-build.yml`。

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
│   ├── island                   宿主与偏好窗口
│   └── island-port              从 xiaotang-daozai（MIT）移植的纯逻辑模块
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
cargo build --release --locked -p island -p island-preferences --bin k-island --bin k-island-preferences

# 移植层测试（改写环境变量，需串行）
cargo test -p island-port -- --test-threads=1

# 以开发模式加载示例插件（保存即热重载）
cargo run --locked -p island --bin k-island -- --dev-plugins plugins/k.hello

# 帧统计
cargo run --locked -p island --bin k-island -- --stats
```

## 云端构建与签名

- 推送 `main` 会触发 GitHub Actions `Cloud build (Windows x64)`（windows-2025），
  在云端完成依赖获取、workspace 检查、移植层串行测试与未签名 ZIP 打包，无需本机安装 MSVC。
- `crates/island/update-key.hex` 是 k-island 自有的 Ed25519 更新验证公钥；
  对应的 32 字节私钥种子必须离线保管，发布时用 `--key` 传给 `scripts/update-manifest.py`，
  切勿提交进仓库。
- `SignPath test signing` 需要配置仓库变量 `SIGNPATH_ORGANIZATION_ID` 与
  `secrets.SIGNPATH_TEST_API_TOKEN`（使用你自己的 SignPath 组织）。

## 插件

插件是单个 `init.lua`，由宿主提供布局与动效。示例见 `plugins/k.hello/`，
完整能力清单见 `docs/k-island-merge-plan.md` 第 2 节。

## 致谢

- [Wy2926/nodelane-island](https://github.com/Wy2926/nodelane-island)（GPL-3.0-only）
- [Renly1994/xiaotang-daozai](https://github.com/Renly1994/xiaotang-daozai)（MIT）
