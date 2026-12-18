<div align="center">
  <img src="../../assets/icons/penna.svg" alt="Penna Icon" width="88" height="88" />
  <h1>Penna</h1>
  <p><strong>100% Pure-Rust Native Markdown Viewer &amp; Editor for Windows (Zero WebView · Zero Electron)</strong></p>
  <p>Chromium・Node.js 不要で羽のように軽快に動作する純粋 Rust ネイティブ Markdown ビューア＆エディタ</p>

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
    <strong>日本語</strong> ·
    <a href="README.zh-CN.md">简体中文</a>
  </p>
</div>

<p align="center">
  <img src="../images/penna-workspace-dark.png" alt="Penna Compact Workspace View" width="90%" />
</p>

---

**Penna**（ラテン語で *羽・羽ペン*）は、Electron・WebView・Node.js を一切使わず **単一ネイティブバイナリ（`~20 MiB`）** として動作する高速 Markdown ビューア＆エディタです。  
PRD や技術仕様書、ノートを快適に閲覧・編集でき、外部 AI コーディングエージェントによるファイル更新も競合なくリアルタイムに反映します。

---

## ダウンロードとインストール (Windows x64)

[GitHub Releases](https://github.com/seobaeksol/Penna/releases/latest) から用途に合わせて配布形式を選択してください。

| 配布形式 | ファイル名 | 特徴・推奨環境 |
| :--- | :--- | :--- |
| **Windows インストーラ** *(推奨)* | `Penna-1.1.0-Setup-x64.exe` | Inno Setup 7 ベースの 4 言語（英語 / 韓国語 / 日本語 / 簡体字中国語）ウィザード、`.md`/`.markdown` 関連付け、スタートメニュー登録、任意の `PATH` 登録、クリーンアンインストール対応（`%APPDATA%\Penna\config.toml`） |
| **ポータブル ZIP** *(インストール不要)* | `Penna-1.1.0-Portable-x64.zip` | 展開してすぐ `penna.exe` を起動可能。同梱の `penna.portable` マーカーにより `config.toml` とカスタム `fonts\` がフォルダ内に自己完結保存されます |

### チェックサム検証 (`SHA256SUMS.txt`)

```powershell
Get-FileHash .\Penna-1.1.0-Setup-x64.exe -Algorithm SHA256
Get-FileHash .\Penna-1.1.0-Portable-x64.zip -Algorithm SHA256
```

---

## 主な機能

- **100% Pure Rust & GPU アクセラレーション UI:** `iced 0.14.0`（`wgpu` / `tiny-skia`）によるネイティブ描画と `< 25 MiB` の単一バイナリ。
- **リッチ Markdown 対応:**
  - 標準 **GFM**（表の配置指定、ネストされたタスクリスト、脚注、取り消し線）+ **YAML Frontmatter**
  - **GitHub Alerts**（`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`）
  - **LaTeX 数式**（`latex-rust` -> SVG -> `tiny-skia`）および通貨記号（`$100`）の誤認防止
  - **Mermaid ダイアグラム**（`mermaid-rs-renderer`: Flowchart, Sequence, State, Class, ER, XY Chart, Pie）および構文エラー時の安全なフォールバック表示
  - **Antigravity Carousel**（`carousel` スライドブロック）、**`syntect` シンタックスハイライト**、**ローカル画像 Lightbox**
- **3 つの閲覧・編集モード＋CJK / IME 対応:**
  - **リーダー (Reader):** チェックボックスをクリックすると空白・インデント・`CRLF`/`LF` を保持したまま 3 バイト（`[ ]` <-> `[x]`）のみを置換。
  - **分割 (Split):** `ropey` ベースの高速エディタ＋スラッシュスニペットバー＋リアルタイムプレビュー。
  - **ライブ (Live Hybrid):** ブロッククリックによるインライン編集と Markdown テーブル行・列追加／整形ヘルパー。
- **OS ロケール自動検出 UI (`en` / `ko` / `ja` / `zh-CN`):**
  - OS のシステム言語を自動判定し（未対応言語は英語にフォールバック）、`設定 -> 外観` からいつでも手動切替できます。
- **モダンなワークスペース UX:**
  - VS Code / Zed スタイルの **Compact タイトルバー** を既定採用（設定から **OS 標準タイトルバー** へ切替可能）
  - **外部変更監視（`notify` + `blake3`）:** 自身の保存エコーを除外し、未保存編集がある場合は安全な競合バナーを表示
  - **ワンクリックエクスポート:** 単体 **HTML5** および複数ページ **A4 PDF** 出力

<p align="center">
  <img src="../images/penna-rich-markdown-dark.png" alt="Rich Markdown Alerts Rendering" width="48%" />
  <img src="../images/penna-settings-dark.png" alt="Settings Modal" width="48%" />
</p>

---

## 主なキーボードショートカット

| ショートカット | 動作 |
| :--- | :--- |
| `Ctrl+O` / `Ctrl+Shift+O` | ファイルを開く / ワークスペースフォルダを開く |
| `Ctrl+P` | クイックオープン（ワークスペース内あいまい検索） |
| `Ctrl+N` / `Ctrl+Shift+T` | 新規タブ / 閉じたタブを再開 |
| `Ctrl+E` | リーダー / 分割モード切替 |
| `Ctrl+S` / `Ctrl+Shift+S` | 保存 / 名前を付けて保存 |
| `Ctrl+F` / `Ctrl+H` | 検索 / 置換 |
| `Ctrl+B` / `Ctrl+Shift+L` | ファイルサイドバー / 目次(TOC) 切替 |
| `Ctrl+,` | 設定ウィンドウを開く |

---

## 同梱フォント (SIL OFL 1.1) とカスタムフォント

- **本文デフォルト:** `Pretendard`（プリセット: `Wanted Sans`, `SUIT`, `Gowun Batang`, `System`）
- **等幅デフォルト:** `JetBrains Mono`（プリセット: `D2Coding`, `System`）
- **カスタムフォント:** インストール版は `%APPDATA%\Penna\fonts\`、ポータブル版は実行ファイル横の `fonts\` に `.ttf`/`.otf` を配置し、`設定 -> タイポグラフィ` でフォント名を指定できます。

---

## アーキテクチャとソースビルド

Penna は厳格な **5 クレート単方向アーキテクチャ**（`TECH-02`）と全ドメインクレートでの `#![forbid(unsafe_code)]` を徹底しています。

| クレート | 責務 |
| :--- | :--- |
| `penna-core` | `DocumentIr`、`pulldown-cmark` パーサ、Alerts/Carousel/Frontmatter/TOC、バイトスパン置換 |
| `penna-editor` | `ropey` テキストバッファ、Undo/Redo、表ヘルパー、スラッシュコマンド、検索・置換 |
| `penna-render` | `syntect`、純粋 Rust Mermaid/LaTeX -> SVG -> `tiny-skia` ラスタライズ、`128 MB` LRU キャッシュ、HTML/PDF 出力 |
| `penna-fs` | アトミック書き込み（`tempfile`）、`notify` + `blake3` 監視、Portable/AppData `config.toml`、ワークスペース走査 |
| `penna-app` | `iced 0.14.0` GPU UI シェル、Compact タイトルバー、マルチタブ、`rfd` ネイティブダイアログ、実行時 i18n |

### ビルド＆検証コマンド (Windows PowerShell)

```powershell
# Rust ツールチェーンと Windows SDK の確認
.\scripts\cargo-msvc.cmd check-env

# フォーマット・Clippy(-D warnings)・全テスト・cargo doc・境界チェック
.\scripts\cargo-msvc.cmd verify

# ヘッドレス UI スナップショット（19 枚）取得
.\scripts\cargo-msvc.cmd ui-capture

# リリースバイナリ + Windows Installer(.exe) + Portable ZIP(.zip) + SHA256SUMS.txt 作成
.\scripts\cargo-msvc.cmd dist
```

---

## 設計ドキュメント索引 (英語)

| 分野 | 文書 ID | ファイル |
| :--- | :--- | :--- |
| プロダクト概要 | `PRD-01` | [01-product-overview.md](../prd/01-product-overview.md) |
| 機能仕様 | `PRD-02` | [02-functional-spec.md](../prd/02-functional-spec.md) |
| UX & デザイントークン | `PRD-03` | [03-ux-and-design-spec.md](../prd/03-ux-and-design-spec.md) |
| ビジュアル基準 | `DESIGN-01` | [antigravity-visual-benchmark.md](../design/antigravity-visual-benchmark.md) |
| 技術選定 & ADR | `TECH-01` | [01-tech-stack-evaluation.md](../tech/01-tech-stack-evaluation.md) |
| システムアーキテクチャ | `TECH-02` | [02-system-architecture.md](../tech/02-system-architecture.md) |
| 実装ロードマップ | `TECH-03` | [03-implementation-roadmap.md](../tech/03-implementation-roadmap.md) |

---

## コントリビュート＆ライセンス

- コントリビュートガイド: [CONTRIBUTING.md](../../CONTRIBUTING.md)
- 変更履歴: [CHANGELOG.md](../../CHANGELOG.md)
- セキュリティポリシー: [SECURITY.md](../../SECURITY.md)
- ライセンス: [MIT](../../LICENSE-MIT) または [Apache-2.0](../../LICENSE-APACHE) のデュアルライセンス。同梱フォントは `assets/fonts/` 配下の SIL OFL 1.1 ライセンスに従います。
