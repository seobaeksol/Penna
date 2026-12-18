# Penna Bundled Fonts (`assets/fonts/`)

Penna bundles a curated set of **SIL Open Font License 1.1 (OFL-1.1)** Korean + English fonts under `assets/fonts/` and loads them lazily on demand so the native binary (`penna.exe`) stays compact (`< 25 MB`).

## 1. Prose Fonts (`prose_font`)

| Preset | Folder | Version | License | Upstream |
| :--- | :--- | :--- | :--- | :--- |
| **Pretendard** *(Default)* | `pretendard/` | `v1.3.9` | SIL OFL 1.1 | `orioncactus/pretendard` |
| **Wanted Sans** | `wanted-sans/` | `v1.0.3` | SIL OFL 1.1 | `wanteddev/wanted-sans` |
| **SUIT** | `suit/` | `v2.0.5` | SIL OFL 1.1 | `sun-typeface/SUIT` |
| **Gowun Batang** | `gowun-batang/` | Google Fonts | SIL OFL 1.1 | `yangheeryu/Gowun-Batang` |
| **System** | *(OS fallback)* | — | — | `Malgun Gothic` → `Segoe UI` |

## 2. Code / Monospace Fonts (`mono_font`)

| Preset | Folder | Version | License | Upstream |
| :--- | :--- | :--- | :--- | :--- |
| **JetBrains Mono** *(Default)* | `jetbrains-mono/` | `v2.304` | SIL OFL 1.1 | `JetBrains/JetBrainsMono` |
| **D2Coding** | `d2coding/` | `VER1.4.0` | SIL OFL 1.1 | `naver/d2-coding-font` |
| **System** | *(OS fallback)* | — | — | `Cascadia Mono` → `Consolas` |

## 3. Custom User Fonts

1. **OS-installed font:** Open the **Font** bar in Penna (or edit `%APPDATA%\Penna\config.toml`) and enter any installed font family name (e.g., `Noto Sans KR`, `Cascadia Code`, `NanumSquare`).
2. **Drop-in `.ttf` / `.otf` files:** Place custom `.ttf` or `.otf` font files inside `%APPDATA%\Penna\fonts\` (`AppConfig::default_fonts_dir()`), and Penna will automatically load them at startup so you can select them by family name.
