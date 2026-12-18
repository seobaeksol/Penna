<div align="center">
  <img src="../../assets/icons/penna.svg" alt="Penna Icon" width="88" height="88" />
  <h1>Penna</h1>
  <p><strong>100% Pure-Rust Native Markdown Viewer &amp; Editor for Windows (Zero WebView · Zero Electron)</strong></p>
  <p>轻盈优雅的 100% 纯 Rust 原生 Markdown 阅读器与编辑器（零 WebView · 零 Electron）</p>

  <p>
    <a href="https://github.com/seobaeksol/Penna/releases/latest"><img src="https://img.shields.io/github/v/release/seobaeksol/Penna?label=release&color=2563eb" alt="Latest Release" /></a>
    <a href="https://github.com/seobaeksol/Penna/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seobaeksol/Penna/ci.yml?branch=main&label=CI" alt="CI Status" /></a>
    <a href="../../LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License" /></a>
    <img src="https://img.shields.io/badge/rust-1.98%2B-orange.svg" alt="Rust 1.98+" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6.svg" alt="Windows x64" />
  </p>

  <p>
    <a href="../../README.md">English</a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.ja.md">日本語</a> ·
    <strong>简体中文</strong>
  </p>
</div>

<p align="center">
  <img src="../images/penna-workspace-dark.png" alt="Penna Compact Workspace View" width="90%" />
</p>

---

**Penna**（拉丁语意为 *羽毛 · 鹅毛笔*）是一款编译为 **单个原生二进制文件（`~20 MiB`）** 的高性能 Markdown 阅读器与编辑器，完全无需 Electron、WebView 或 Node.js 运行时。  
适合高效阅读与编写技术文档、PRD 和笔记，并可无冲突地实时同步外部 AI 编程助手对 Markdown 文件的修改。

---

## 下载与安装 (Windows x64)

请前往 [GitHub Releases](https://github.com/seobaeksol/Penna/releases/latest) 选择适合您的分发版本：

| 分发版本 | 文件名 | 特点与适用场景 |
| :--- | :--- | :--- |
| **Windows 安装包** *(推荐)* | `Penna-1.1.0-Setup-x64.exe` | 基于 Inno Setup 7 的 4 语言（英语 / 韩语 / 日语 / 简体中文）安装向导，支持 `.md`/`.markdown` 文件关联、开始菜单快捷方式、可选 `PATH` 注册及完整卸载（`%APPDATA%\Penna\config.toml`） |
| **绿色便携版 (Portable ZIP)** | `Penna-1.1.0-Portable-x64.zip` | 解压即可运行 `penna.exe`。内置 `penna.portable` 标记文件，可将 `config.toml` 与自定义 `fonts\` 全部独立保存在程序目录内 |

### 校验和验证 (`SHA256SUMS.txt`)

```powershell
Get-FileHash .\Penna-1.1.0-Setup-x64.exe -Algorithm SHA256
Get-FileHash .\Penna-1.1.0-Portable-x64.zip -Algorithm SHA256
```

---

## 核心特性

- **100% 纯 Rust 与 GPU 加速界面：** 基于 `iced 0.14.0`（`wgpu` / `tiny-skia`）原生渲染，单个 Windows 可执行文件 `< 25 MiB`。
- **丰富的 Markdown 渲染支持：**
  - 标准 **GFM**（表格对齐、嵌套任务列表、脚注、删除线）+ **YAML Frontmatter**
  - **GitHub Alerts**（`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`）
  - **LaTeX 数学公式**（`latex-rust` -> SVG -> `tiny-skia`）及货币符号（`$100`）防误判保护
  - **Mermaid 图表**（`mermaid-rs-renderer`: Flowchart, Sequence, State, Class, ER, XY Chart, Pie），语法错误时安全降级为源码与警告徽章
  - **Antigravity Carousel**（`carousel` 轮播块）、**`syntect` 语法高亮**与 **本地图片 Lightbox 灯箱**
- **三种阅读 / 编辑模式 + CJK 排版与输入法：**
  - **阅读模式 (Reader):** 点击任务复选框时仅替换 3 字节（`[ ]` <-> `[x]`），完整保留缩进、空格与 `CRLF`/`LF` 换行符。
  - **分栏模式 (Split):** 基于 `ropey` 的高速源码编辑器 + 快捷片段工具栏 + 实时预览。
  - **实时模式 (Live Hybrid):** 点击段落即可行内编辑，内置 Markdown 表格增删行列与对齐格式化工具。
- **自动检测系统语言 (`en` / `ko` / `ja` / `zh-CN`)：**
  - 启动时自动匹配操作系统语言（不支持的语言默认回退到英语），也可随时在 `设置 -> 外观` 中手动切换。
- **现代工作区体验：**
  - 默认采用 VS Code / Zed 风格 **Compact 无边框标题栏**（可在设置中切换为 **系统原生标题栏**）
  - **外部变更监听（`notify` + `blake3`）：** 自动过滤自身写入回声，当本地存在未保存修改时弹出无损冲突横幅
  - **一键导出：** 导出独立 **HTML5** 单文件与多页 **A4 PDF** 文档

<p align="center">
  <img src="../images/penna-rich-markdown-dark.png" alt="Rich Markdown Alerts Rendering" width="48%" />
  <img src="../images/penna-settings-dark.png" alt="Settings Modal" width="48%" />
</p>

---

## 常用快捷键

| 快捷键 | 功能 |
| :--- | :--- |
| `Ctrl+O` / `Ctrl+Shift+O` | 打开文件 / 打开工作区文件夹 |
| `Ctrl+P` | 快速打开（工作区文件模糊搜索） |
| `Ctrl+N` / `Ctrl+Shift+T` | 新建标签页 / 重新打开已关闭标签页 |
| `Ctrl+E` | 切换阅读 / 分栏模式 |
| `Ctrl+S` / `Ctrl+Shift+S` | 保存 / 另存为 |
| `Ctrl+F` / `Ctrl+H` | 文档内查找 / 替换 |
| `Ctrl+B` / `Ctrl+Shift+L` | 切换左侧文件树 / 右侧目录大纲 (TOC) |
| `Ctrl+,` | 打开设置面板 |

---

## 内置字体 (SIL OFL 1.1) 与自定义字体

- **默认正文字体：** `Pretendard`（可选预设：`Wanted Sans`, `SUIT`, `Gowun Batang`, `System`）
- **默认等宽字体：** `JetBrains Mono`（可选预设：`D2Coding`, `System`）
- **自定义字体：** 将 `.ttf`/`.otf` 字体文件放入 `%APPDATA%\Penna\fonts\`（安装版）或 `penna.exe` 同级 `fonts\` 目录（便携版），即可在 `设置 -> 排版字体` 中填写字体名称启用。

---

## 架构与源码构建

Penna 严格遵循 **5 Crate 单向边界架构**（`TECH-02`），并在所有领域 Crate 中强制启用 `#![forbid(unsafe_code)]`：

| Crate | 职责 |
| :--- | :--- |
| `penna-core` | `DocumentIr`、`pulldown-cmark` 解析器、Alerts/Carousel/Frontmatter/TOC、字节范围精确编辑 |
| `penna-editor` | `ropey` 文本缓冲区、撤销/重做、表格助手、斜杠命令、查找与替换 |
| `penna-render` | `syntect`、纯 Rust Mermaid/LaTeX -> SVG -> `tiny-skia` 光栅化、`128 MB` LRU 缓存、HTML/PDF 导出 |
| `penna-fs` | 原子写入（`tempfile`）、`notify` + `blake3` 文件监听、便携版/AppData `config.toml`、工作区扫描 |
| `penna-app` | `iced 0.14.0` GPU 界面外壳、Compact 标题栏、多标签页、`rfd` 原生文件对话框、运行时多语言 |

### 构建与验证命令 (Windows PowerShell)

```powershell
# 检查 Rust 工具链、Git 与 Windows SDK 环境
.\scripts\cargo-msvc.cmd check-env

# 运行格式检查、Clippy(-D warnings)、全量测试、cargo doc 与架构边界检查
.\scripts\cargo-msvc.cmd verify

# 捕获无头 UI 快照（在 target/ui-captures 生成 19 张截图）
.\scripts\cargo-msvc.cmd ui-capture

# 构建 Release 二进制 + Windows 安装包 (.exe) + 便携 ZIP (.zip) + SHA256SUMS.txt
.\scripts\cargo-msvc.cmd dist
```

---

## 设计文档索引 (英文)

| 类别 | 文档编号 | 文件 |
| :--- | :--- | :--- |
| 产品规划 | `PRD-01` | [01-product-overview.md](../prd/01-product-overview.md) |
| 功能规范 | `PRD-02` | [02-functional-spec.md](../prd/02-functional-spec.md) |
| UX 与设计规范 | `PRD-03` | [03-ux-and-design-spec.md](../prd/03-ux-and-design-spec.md) |
| 视觉基准 | `DESIGN-01` | [antigravity-visual-benchmark.md](../design/antigravity-visual-benchmark.md) |
| 技术选型 & ADR | `TECH-01` | [01-tech-stack-evaluation.md](../tech/01-tech-stack-evaluation.md) |
| 系统架构 | `TECH-02` | [02-system-architecture.md](../tech/02-system-architecture.md) |
| 实施路线图 | `TECH-03` | [03-implementation-roadmap.md](../tech/03-implementation-roadmap.md) |

---

## 贡献与开源许可

- 贡献指南：[CONTRIBUTING.md](../../CONTRIBUTING.md)
- 更新日志：[CHANGELOG.md](../../CHANGELOG.md)
- 安全策略：[SECURITY.md](../../SECURITY.md)
- 开源协议：采用 [MIT](../../LICENSE-MIT) 与 [Apache-2.0](../../LICENSE-APACHE) 双重许可；内置字体遵循 `assets/fonts/` 中各自的 SIL OFL 1.1 协议。
