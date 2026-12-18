use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::error::FsError;
use crate::io::atomic_write;

/// Theme mode preference persisted in `config.toml` (`PRD-02` `F-04.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeSetting {
    /// Follow OS dark/light preference.
    #[default]
    System,
    /// Force Light mode.
    Light,
    /// Force Dark mode.
    Dark,
}

/// Top tab-bar horizontal scrollbar presentation mode (`Hidden` vs `Thin`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TabScrollbarMode {
    /// Option B: hidden scrollbar (wheel-only horizontal scrolling, default).
    #[default]
    Hidden,
    /// Option A: 3px ultra-thin horizontal indicator with 2px spacing below tabs.
    Thin,
}

/// Window titlebar presentation mode (`Compact` vs `Native`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TitlebarStyle {
    /// Borderless compact titlebar integrated into the tab strip (default).
    #[default]
    Compact,
    /// Standard OS native window titlebar and borders.
    Native,
}

/// UI language preference persisted in `config.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LanguageSetting {
    /// Detect OS system locale automatically (falls back to English if unsupported).
    #[default]
    System,
    /// English (`en`).
    En,
    /// Korean (`ko`).
    Ko,
    /// Japanese (`ja`).
    Ja,
    /// Simplified Chinese (`zh-CN`).
    ZhCn,
}

/// Readable document column width preset (`PRD-02` `F-04.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReadableWidth {
    /// `640px` narrow reading column.
    Narrow,
    /// `780px` default editorial width (`PRD-03`).
    #[default]
    Medium,
    /// `960px` wide column.
    Wide,
    /// Full available viewport width.
    Full,
}

impl ReadableWidth {
    /// Returns the maximum prose width in logical pixels (`None` for full width).
    pub fn max_width_px(self) -> Option<u32> {
        match self {
            Self::Narrow => Some(640),
            Self::Medium => Some(780),
            Self::Wide => Some(960),
            Self::Full => None,
        }
    }
}

/// Default bundled prose font family (`SIL OFL 1.1`).
pub const DEFAULT_PROSE_FONT: &str = "Pretendard";

/// Default bundled monospace code font family (`SIL OFL 1.1`).
pub const DEFAULT_MONO_FONT: &str = "JetBrains Mono";

/// Maximum number of recent workspaces persisted in `config.toml`.
pub(crate) const MAX_RECENT_WORKSPACES: usize = 10;

/// Maximum number of recent files persisted in `config.toml`.
pub(crate) const MAX_RECENT_FILES: usize = 15;

/// Persisted user configuration stored at `%APPDATA%\Penna\config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Selected UI language (`System`, `en`, `ko`, `ja`, `zh-cn`).
    pub language: LanguageSetting,
    /// Selected visual theme.
    pub theme: ThemeSetting,
    /// Prose max-width preset.
    pub readable_width: ReadableWidth,
    /// Selected prose font preset (`Pretendard`, `Wanted Sans`, `SUIT`, `Gowun Batang`, `System`) or custom font family.
    pub prose_font: String,
    /// Selected monospace font preset (`JetBrains Mono`, `D2Coding`, `System`) or custom font family.
    pub mono_font: String,
    /// Base body font size (`14..=22` px).
    pub font_size_px: u16,
    /// Body line height multiplier (`1.5..=1.9`).
    pub line_height: f32,
    /// Whether fenced code blocks show line numbers.
    pub show_code_line_numbers: bool,
    /// Top tab bar horizontal scrollbar mode (`Hidden` or `Thin`).
    pub tab_scrollbar: TabScrollbarMode,
    /// Window titlebar presentation (`Compact` or `Native`).
    pub titlebar_style: TitlebarStyle,
    /// Relative folder name for pasted/dropped images.
    pub assets_dir: String,
    /// Last window width in logical pixels (`800..=7680`).
    pub window_width: u32,
    /// Last window height in logical pixels (`520..=4320`).
    pub window_height: u32,
    /// Last opened workspace directory path.
    pub last_workspace: Option<PathBuf>,
    /// Recently opened workspace directory paths.
    pub recent_workspaces: Vec<PathBuf>,
    /// Recently opened document paths.
    pub recent_files: Vec<PathBuf>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: LanguageSetting::System,
            theme: ThemeSetting::System,
            readable_width: ReadableWidth::Medium,
            prose_font: DEFAULT_PROSE_FONT.to_string(),
            mono_font: DEFAULT_MONO_FONT.to_string(),
            font_size_px: 16,
            line_height: 1.7,
            show_code_line_numbers: false,
            tab_scrollbar: TabScrollbarMode::Hidden,
            titlebar_style: TitlebarStyle::Compact,
            assets_dir: "assets".to_string(),
            window_width: 1280,
            window_height: 820,
            last_workspace: None,
            recent_workspaces: Vec::new(),
            recent_files: Vec::new(),
        }
    }
}

impl AppConfig {
    /// Records `path` as the active/most-recent workspace folder, deduplicated and bounded.
    pub fn record_recent_workspace(&mut self, path: PathBuf) {
        if path.as_os_str().is_empty() {
            return;
        }
        self.last_workspace = Some(path.clone());
        push_recent_path(&mut self.recent_workspaces, path, MAX_RECENT_WORKSPACES);
    }

    /// Records `path` as the most-recent opened file, deduplicated and bounded.
    pub fn record_recent_file(&mut self, path: PathBuf) {
        if path.as_os_str().is_empty() {
            return;
        }
        push_recent_path(&mut self.recent_files, path, MAX_RECENT_FILES);
    }

    /// Clamps numeric fields to `PRD-02` `F-04.1` bounds.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        self.font_size_px = self.font_size_px.clamp(14, 22);
        if self.line_height.is_finite() {
            self.line_height = self.line_height.clamp(1.5, 1.9);
        } else {
            self.line_height = 1.7;
        }
        self.prose_font = self.prose_font.trim().to_string();
        if self.prose_font.is_empty() {
            self.prose_font = DEFAULT_PROSE_FONT.to_string();
        }
        self.mono_font = self.mono_font.trim().to_string();
        if self.mono_font.is_empty() {
            self.mono_font = DEFAULT_MONO_FONT.to_string();
        }
        if self.assets_dir.trim().is_empty() {
            self.assets_dir = "assets".to_string();
        }
        self.window_width = self.window_width.clamp(800, 7680);
        self.window_height = self.window_height.clamp(520, 4320);
        if self
            .last_workspace
            .as_ref()
            .is_some_and(|p| p.as_os_str().is_empty())
        {
            self.last_workspace = None;
        }
        self.recent_workspaces.retain(|p| !p.as_os_str().is_empty());
        self.recent_workspaces.truncate(MAX_RECENT_WORKSPACES);
        self.recent_files.retain(|p| !p.as_os_str().is_empty());
        self.recent_files.truncate(MAX_RECENT_FILES);
        self
    }

    /// Returns the configuration path (`<exe_dir>\config.toml` in Portable mode, else `%APPDATA%\Penna\config.toml`).
    pub fn default_config_path() -> Option<PathBuf> {
        if let Some(exe_dir) = portable_root() {
            return Self::config_path_for_portable_root(&exe_dir);
        }
        ProjectDirs::from("io", "Penna", "Penna").map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// Returns `<root>/config.toml` if a `penna.portable` marker file exists inside `root`.
    pub fn config_path_for_portable_root(root: &Path) -> Option<PathBuf> {
        root.join("penna.portable")
            .is_file()
            .then(|| root.join("config.toml"))
    }

    /// Returns the user drop-in custom fonts directory (`<exe_dir>\fonts` in Portable mode, else `%APPDATA%\Penna\fonts`).
    pub fn default_fonts_dir() -> Option<PathBuf> {
        if let Some(exe_dir) = portable_root() {
            return Some(exe_dir.join("fonts"));
        }
        ProjectDirs::from("io", "Penna", "Penna").map(|dirs| dirs.config_dir().join("fonts"))
    }

    /// Loads configuration from `path`, returning `Default` when the file does not exist.
    pub fn load_from(path: &Path) -> Result<Self, FsError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        let parsed: Self = toml::from_str(&raw)?;
        Ok(parsed.sanitized())
    }

    /// Atomically writes sanitized configuration as TOML to `path`.
    pub fn save_to(&self, path: &Path) -> Result<(), FsError> {
        let normalized = self.clone().sanitized();
        let serialized = toml::to_string_pretty(&normalized)?;
        atomic_write(path, serialized.as_bytes())?;
        Ok(())
    }
}

fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join("penna.portable")
        .is_file()
        .then(|| dir.to_path_buf())
}

fn push_recent_path(list: &mut Vec<PathBuf>, path: PathBuf, max_items: usize) {
    list.retain(|existing| !paths_equal_platform(existing, &path));
    list.insert(0, path);
    list.truncate(max_items);
}

fn paths_equal_platform(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy())
    } else {
        a == b
    }
}
