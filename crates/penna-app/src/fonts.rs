use std::borrow::Cow;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use iced::Font;
use iced::font::Weight;
use penna_fs::AppConfig;

/// Bundled or OS-fallback font preset metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FontPreset {
    /// Canonical family name stored in `AppConfig` and passed to `iced::Font::with_name`.
    pub id: &'static str,
    /// Short UI button label.
    pub label: &'static str,
    /// Subfolder under `assets/fonts/`, or `None` for OS system fallback.
    pub folder: Option<&'static str>,
}

/// Curated SIL OFL 1.1 prose font presets + OS fallback.
pub(crate) const PROSE_PRESETS: &[FontPreset] = &[
    FontPreset {
        id: "Pretendard",
        label: "Pretendard",
        folder: Some("pretendard"),
    },
    FontPreset {
        id: "Wanted Sans",
        label: "Wanted Sans",
        folder: Some("wanted-sans"),
    },
    FontPreset {
        id: "SUIT",
        label: "SUIT",
        folder: Some("suit"),
    },
    FontPreset {
        id: "Gowun Batang",
        label: "Gowun Batang",
        folder: Some("gowun-batang"),
    },
    FontPreset {
        id: "System",
        label: "System",
        folder: None,
    },
];

/// Curated SIL OFL 1.1 monospace code font presets + OS fallback.
pub(crate) const MONO_PRESETS: &[FontPreset] = &[
    FontPreset {
        id: "JetBrains Mono",
        label: "JetBrains Mono",
        folder: Some("jetbrains-mono"),
    },
    FontPreset {
        id: "D2Coding",
        label: "D2Coding",
        folder: Some("d2coding"),
    },
    FontPreset {
        id: "System",
        label: "System",
        folder: None,
    },
];

/// Active resolved `iced::Font` family names for the current session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActiveFonts {
    sans_name: &'static str,
    mono_name: &'static str,
}

impl ActiveFonts {
    /// Resolves `AppConfig::prose_font` and `AppConfig::mono_font` into static `iced` font names.
    pub(crate) fn from_config(config: &AppConfig) -> Self {
        let sans_name = resolve_prose_name(&config.prose_font);
        let mono_name = resolve_mono_name(&config.mono_font);
        Self {
            sans_name,
            mono_name,
        }
    }

    /// Regular prose font.
    pub(crate) const fn sans(self) -> Font {
        Font::with_name(self.sans_name)
    }

    /// Semibold prose font for table headers and outline items.
    pub(crate) const fn sans_semibold(self) -> Font {
        Font {
            weight: Weight::Semibold,
            ..Font::with_name(self.sans_name)
        }
    }

    /// Bold prose font for headings and alert titles.
    pub(crate) const fn sans_bold(self) -> Font {
        Font {
            weight: Weight::Bold,
            ..Font::with_name(self.sans_name)
        }
    }

    /// Monospace font for code blocks, inline code pills, and Split Mode editor.
    pub(crate) const fn mono(self) -> Font {
        Font::with_name(self.mono_name)
    }
}

/// Default `Pretendard` prose font helper for `iced::Settings::default_font`.
pub fn default_sans_font() -> Font {
    ActiveFonts::from_config(&AppConfig::default()).sans()
}

/// Returns the `assets/fonts/<folder>` name if `font_name` matches a bundled preset.
pub(crate) fn preset_folder_key(font_name: &str) -> Option<&'static str> {
    let trimmed = font_name.trim();
    PROSE_PRESETS
        .iter()
        .chain(MONO_PRESETS.iter())
        .find(|p| p.id.eq_ignore_ascii_case(trimmed))
        .and_then(|p| p.folder)
}

/// Loads `.ttf`/`.otf` bytes for a bundled preset matching `font_name`, if present on disk.
pub(crate) fn load_preset_font_bytes(font_name: &str) -> Vec<Cow<'static, [u8]>> {
    let Some(folder) = preset_folder_key(font_name) else {
        return Vec::new();
    };
    let Some(root) = find_assets_fonts_root() else {
        return Vec::new();
    };
    read_font_files_in_dir(&root.join(folder))
}

/// Loads user-supplied `.ttf`/`.otf` files from `%APPDATA%\Penna\fonts\` (if present).
pub(crate) fn load_user_custom_font_bytes() -> Vec<Cow<'static, [u8]>> {
    let Some(dir) = AppConfig::default_fonts_dir() else {
        return Vec::new();
    };
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut out = Vec::new();
    collect_font_files_recursive(&dir, &mut out);
    out
}

fn resolve_prose_name(name: &str) -> &'static str {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "Pretendard";
    }
    if trimmed.eq_ignore_ascii_case("System") {
        return detected_system_sans();
    }
    if let Some(preset) = PROSE_PRESETS
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(trimmed))
    {
        return preset.id;
    }
    intern_font_name(trimmed)
}

fn resolve_mono_name(name: &str) -> &'static str {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "JetBrains Mono";
    }
    if trimmed.eq_ignore_ascii_case("System") {
        return detected_system_mono();
    }
    if let Some(preset) = MONO_PRESETS
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(trimmed))
    {
        return preset.id;
    }
    intern_font_name(trimmed)
}

fn intern_font_name(name: &str) -> &'static str {
    static INTERNED: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let set = INTERNED.get_or_init(|| Mutex::new(HashSet::new()));
    let mut guard = set
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(&existing) = guard.get(name) {
        return existing;
    }
    let leaked: &'static str = Box::leak(name.to_owned().into_boxed_str());
    guard.insert(leaked);
    leaked
}

fn find_assets_fonts_root() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        let beside_exe = exe_dir.join("assets").join("fonts");
        if beside_exe.is_dir() {
            return Some(beside_exe);
        }
    }

    let cwd_fonts = PathBuf::from("assets").join("fonts");
    if cwd_fonts.is_dir() {
        return Some(cwd_fonts);
    }

    let repo_fonts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets")
        .join("fonts");
    if repo_fonts.is_dir() {
        return Some(repo_fonts);
    }

    None
}

fn read_font_files_in_dir(dir: &Path) -> Vec<Cow<'static, [u8]>> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| is_font_file(path))
        .collect();
    paths.sort();
    for path in paths {
        if let Ok(bytes) = fs::read(path) {
            out.push(Cow::Owned(bytes));
        }
    }
    out
}

fn collect_font_files_recursive(dir: &Path, out: &mut Vec<Cow<'static, [u8]>>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_font_files_recursive(&path, out);
        } else if is_font_file(&path)
            && let Ok(bytes) = fs::read(path)
        {
            out.push(Cow::Owned(bytes));
        }
    }
}

fn is_font_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"))
}

fn windows_font_exists(candidates: &[&str]) -> bool {
    let sys_fonts = Path::new(r"C:\Windows\Fonts");
    let local_fonts = std::env::var_os("LOCALAPPDATA").map(|p| {
        Path::new(&p)
            .join("Microsoft")
            .join("Windows")
            .join("Fonts")
    });
    candidates.iter().any(|file| {
        sys_fonts.join(file).exists()
            || local_fonts
                .as_ref()
                .is_some_and(|dir| dir.join(file).exists())
    })
}

fn detected_system_sans() -> &'static str {
    static SYS_SANS: OnceLock<&'static str> = OnceLock::new();
    SYS_SANS.get_or_init(|| {
        if windows_font_exists(&["malgun.ttf"]) {
            "Malgun Gothic"
        } else {
            "Segoe UI"
        }
    })
}

fn detected_system_mono() -> &'static str {
    static SYS_MONO: OnceLock<&'static str> = OnceLock::new();
    SYS_MONO.get_or_init(|| {
        if windows_font_exists(&["CascadiaMono.ttf"]) {
            "Cascadia Mono"
        } else {
            "Consolas"
        }
    })
}
