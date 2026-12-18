use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::Task;
use iced::clipboard;
use iced::font;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::widget::image::Handle;
use iced::widget::operation::{scroll_by, snap_to};
use iced::widget::scrollable::{AbsoluteOffset, RelativeOffset};
use iced::widget::text_editor;
use penna_core::{BlockKind, BlockNode, InlineNode, parse_document};
use penna_editor::{
    SearchOptions, SlashCommand, add_table_column, add_table_row, format_markdown_table,
    replace_all_in_buffer, should_trigger_slash_menu,
};
use penna_fs::{
    AppConfig, DocumentWatcher, ExternalChangeEvent, LanguageSetting, ReadableWidth, ReloadPolicy,
    TabScrollbarMode, ThemeSetting, TitlebarStyle, WorkspaceEntry, atomic_write, decide_reload,
    fuzzy_score, save_asset_image, scan_workspace_markdown,
};
use penna_render::{
    AssetKind, DEFAULT_CACHE_BUDGET_BYTES, RenderAssetKey, RenderOutcome, RenderRequest,
    RenderWorkerPool, SvgRasterizer, SyntectHighlighter, ThemeMode, content_hash,
    decode_image_bytes, export_html, export_pdf,
};

use crate::chrome::tab_bar_scroll_id;

use crate::fonts::{
    ActiveFonts, load_preset_font_bytes, load_user_custom_font_bytes, preset_folder_key,
};
use crate::i18n::{Locale, UiStrings, resolve_locale, ui_strings};
use crate::image_bridge::rgba_to_iced_handle;
use crate::render_doc::doc_scroll_id;
use crate::tabs::DocumentTab;

/// Active UI view mode (`PRD-02` `F-02.1` + Start screen + Phase 0 Spike A).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    /// Start / Welcome screen shown when no document is open yet.
    Welcome,
    /// Distraction-free reading mode with surgical checkbox toggling.
    Reader,
    /// Left Markdown source editor + right live rendered preview.
    Split,
    /// Inline block-level Live Hybrid editing mode (`v1.0` `F-02.5`).
    Live,
    /// Phase 0 Spike A Korean IME and DirectWrite font validation tab.
    ImeSpike,
}

/// Active secondary bar beneath the main top toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActiveTopBar {
    None,
    Search { show_replace: bool },
}

/// Active category inside the Settings modal (`Ctrl+,`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    /// Titlebar, theme, and tab scrollbar options.
    Appearance,
    /// Prose/code fonts, size, and line height.
    Typography,
    /// Readable width and code block line numbers.
    Editor,
    /// Asset folder and recent history.
    Workspace,
}

/// Lightweight anchored popup menus (hamburger menu, tab overflow, status-bar width).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PopupOverlay {
    None,
    HamburgerMenu,
    TabOverflowMenu,
    WidthMenu,
}

/// Measured dimensions of the horizontal tab-bar viewport for overflow detection.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TabBarMetrics {
    pub content_width: f32,
    pub viewport_width: f32,
}

/// Pending close action awaiting user confirmation on unsaved edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingClose {
    Tab(usize),
    Window(iced::window::Id),
}

/// Active modal overlay (`Ctrl+P` Quick Open, image Lightbox, Settings, or unsaved confirmation).
#[derive(Debug, Clone)]
pub(crate) enum ModalOverlay {
    None,
    QuickOpen {
        query: String,
    },
    Lightbox {
        title: String,
        handle: Handle,
        width: u32,
        height: u32,
    },
    Settings {
        section: SettingsSection,
    },
    UnsavedConfirm(PendingClose),
}

/// Async raster asset state cached in the UI shell.
#[derive(Debug, Clone)]
pub(crate) enum CachedAsset {
    /// Submitted to background worker pool, awaiting `AssetReady`.
    Pending,
    /// Rasterized RGBA handle ready for display.
    Ready {
        /// `iced` straight-RGBA image handle.
        handle: Handle,
        /// Rendered pixel width.
        width: u32,
    },
    /// Graceful degradation fallback when Mermaid/LaTeX syntax is invalid.
    Fallback {
        /// Error explanation.
        reason: String,
        /// Original source block text.
        raw_source: String,
    },
}

/// Application messages driving the Elm-style `iced` update loop.
#[derive(Debug, Clone)]
pub enum Message {
    /// Periodic 50ms poll for background render results and external file events.
    Tick,
    /// Switch between Reader, Split, Live, and IME Spike modes.
    SwitchMode(AppMode),
    /// Toggle Light / Dark theme palette.
    ToggleTheme,
    /// Show or hide the workspace file tree sidebar.
    ToggleSidebar,
    /// Show or hide the Table of Contents outline sidebar.
    ToggleToc,
    /// Show or hide the in-document search bar (`Ctrl+F`).
    ToggleSearch,
    /// Toggle the Replace input row inside the search bar (`Ctrl+H`).
    ToggleReplace,
    /// Update search query string.
    SearchQueryChanged(String),
    /// Update replacement string.
    ReplaceQueryChanged(String),
    /// Replace all search occurrences in the active tab.
    ReplaceAllMatches,
    /// Surgical 3-byte task list checkbox toggle from Reader Mode.
    ToggleCheckbox(Range<usize>),
    /// Copy fenced code block contents to the system clipboard.
    CopyCode(u64, String),
    /// Advance or rewind an Antigravity `carousel` block.
    CarouselStep {
        /// Stable `BlockNode.id` of the carousel.
        block_id: u64,
        /// `+1` or `-1` slide delta.
        delta: isize,
        /// Total slide count.
        total: usize,
    },
    /// Source editor widget interaction (`Split` mode).
    EditorAction(text_editor::Action),
    /// Insert a slash-command Markdown template into the editor.
    InsertSnippet(SlashCommand),
    /// Atomically save the active tab buffer to disk (`Ctrl+S`).
    SaveDocument,
    /// Open native OS Save As dialog (`Ctrl+Shift+S`).
    SaveDocumentAs,
    /// Completion callback from native OS Save As dialog.
    SaveAsDialogPicked(Option<PathBuf>),
    /// Reload disk changes into the buffer when resolving a conflict.
    ReloadFromDisk,
    /// Dismiss external conflict banner and keep local edits.
    KeepLocalEdits,
    /// Handle clicking a Markdown hyperlink (`#slug`, relative `.md`, or `https://`).
    OpenLink(String),
    /// Jump document scroll position to a byte offset from the TOC panel.
    JumpToOffset(usize),
    /// Update Spike A single-line Korean IME test input.
    ImeSpikeInputChanged(String),
    /// Open a new scratch tab (`Ctrl+N`).
    NewTab,
    /// Switch to tab at index.
    SelectTab(usize),
    /// Close tab at index.
    CloseTab(usize),
    /// Reopen the most recently closed disk-backed tab (`Ctrl+Shift+T`).
    ReopenClosedTab,
    /// Open a Markdown file from the workspace sidebar or Quick Open.
    OpenWorkspaceFile(PathBuf),
    /// Open native OS file picker dialog (`Ctrl+O`).
    OpenFileDialog,
    /// Completion callback from native OS file picker dialog.
    FileDialogPicked(Option<PathBuf>),
    /// Open native OS folder picker dialog (`Ctrl+Shift+O`).
    OpenFolderDialog,
    /// Completion callback from native OS folder picker dialog.
    FolderDialogPicked(Option<PathBuf>),
    /// Switch active workspace root to the given folder path.
    OpenWorkspaceFolder(PathBuf),
    /// Rescan the active workspace folder for Markdown files.
    RefreshWorkspace,
    /// Expand or collapse a directory node in the workspace sidebar.
    ToggleWorkspaceDir(PathBuf),
    /// Switch to the Start / Welcome view.
    ShowWelcome,
    /// Handle drag-and-drop file or folder onto the application window.
    FileDropped(PathBuf),
    /// Open the Quick Open modal (`Ctrl+P`).
    OpenQuickOpen,
    /// Update Quick Open filter query.
    QuickOpenQueryChanged(String),
    /// Open the top-ranked Quick Open match.
    QuickOpenSubmit,
    /// Open an image Lightbox modal.
    OpenLightbox {
        /// Display caption or file path.
        title: String,
        /// Image URL/path used as `AssetKind::LocalImage` key.
        key_source: String,
    },
    /// Close any open modal overlay (`Esc`).
    CloseModal,
    /// Begin inline editing of block `usize` in `AppMode::Live`.
    StartLiveBlockEdit(usize),
    /// Edit action inside the active Live Hybrid block editor.
    LiveBlockAction(text_editor::Action),
    /// Commit the active Live Hybrid block edit.
    CommitLiveBlockEdit,
    /// Cancel the active Live Hybrid block edit.
    CancelLiveBlockEdit,
    /// Append a row to the active Live Hybrid Markdown table.
    LiveTableAddRow,
    /// Append a column to the active Live Hybrid Markdown table.
    LiveTableAddCol,
    /// Format column padding of the active Live Hybrid Markdown table.
    LiveTableFormat,
    /// Export the active document to a standalone HTML file.
    ExportHtml,
    /// Completion callback from HTML export Save As dialog.
    ExportHtmlPicked(Option<PathBuf>),
    /// Export the active document to a multi-page A4 PDF file.
    ExportPdf,
    /// Completion callback from PDF export Save As dialog.
    ExportPdfPicked(Option<PathBuf>),
    /// Intercept OS window close button to guard unsaved changes and persist config.
    WindowCloseRequested(iced::window::Id),
    /// Track latest window size for persistence on exit.
    WindowResized(iced::Size),
    /// Save modified tab(s) and continue the pending close action.
    ConfirmCloseSave,
    /// Discard unsaved changes and continue the pending close action.
    ConfirmCloseDiscard,
    /// Cancel the pending close action.
    ConfirmCloseCancel,
    /// Horizontal mouse-wheel scroll over the top tab bar.
    TabBarWheelScrolled(iced::mouse::ScrollDelta),
    /// Viewport scroll callback from the top tab bar.
    TabBarScrolled(iced::widget::scrollable::Viewport),
    /// Toggle the open-tabs overflow `"..."` popover.
    ToggleTabOverflowMenu,
    /// Toggle the bottom-left `☰` hamburger program menu.
    ToggleHamburgerMenu,
    /// Toggle the bottom-right `Width` preset selector popover.
    ToggleWidthMenu,
    /// Dismiss any open anchored popup menu.
    ClosePopup,
    /// Records the main window ID when opened.
    WindowOpened(iced::window::Id),
    /// Start dragging the borderless compact titlebar window.
    WindowDragStart,
    /// Minimize the main window.
    WindowMinimize,
    /// Toggle maximize/restore on the main window.
    WindowToggleMaximize,
    /// Drag-resize the borderless compact window from an edge or corner.
    WindowDragResize(iced::window::Direction),
    /// Request closing the application (routed through unsaved-changes guard).
    RequestAppClose,
    /// Open the Settings modal (`Ctrl+,`) on the default Appearance section.
    OpenSettings,
    /// Open the Settings modal directly to a specific `SettingsSection`.
    OpenSettingsSection(SettingsSection),
    /// Switch active section inside the open Settings modal.
    SelectSettingsSection(SettingsSection),
    /// Select active UI language (`System`, `En`, `Ko`, `Ja`, `ZhCn`).
    SetLanguage(LanguageSetting),
    /// Set `ThemeSetting` (`System` / `Light` / `Dark`).
    SetThemeSetting(ThemeSetting),
    /// Set `TitlebarStyle` (`Compact` / `Native`) and toggle OS decorations.
    SetTitlebarStyle(TitlebarStyle),
    /// Set `TabScrollbarMode` (`Hidden` / `Thin`).
    SetTabScrollbarMode(TabScrollbarMode),
    /// Adjust body line-height multiplier (`-0.1` or `+0.1`).
    AdjustLineHeight(f32),
    /// Update image assets directory input inside Settings.
    AssetsDirInputChanged(String),
    /// Apply entered image assets directory name.
    ApplyAssetsDir,
    /// Clear persisted recent workspaces and recent files lists.
    ClearRecentHistory,
    /// Select a prose font preset (or `"System"`).
    SelectProseFont(String),
    /// Select a monospace code font preset (or `"System"`).
    SelectMonoFont(String),
    /// Update custom prose font family input.
    CustomProseInputChanged(String),
    /// Update custom monospace font family input.
    CustomMonoInputChanged(String),
    /// Apply the entered custom prose font family name.
    ApplyCustomProseFont,
    /// Apply the entered custom monospace font family name.
    ApplyCustomMonoFont,
    /// Adjust base body font size by delta (`-1` or `+1` px).
    AdjustFontSize(i16),
    /// Change readable prose width preset.
    SetReadableWidth(ReadableWidth),
    /// Toggle fenced code block line numbers.
    ToggleCodeLineNumbers,
    /// Async font-load completion from `iced::font::load`.
    FontLoaded(Result<(), font::Error>),
    /// Global keyboard shortcut handler.
    KeyboardShortcut(Key, Modifiers),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConfigPersistence {
    Enabled,
    Disabled,
}

/// Root application state owning domain engines without duplicating parsing/editing logic.
pub struct PennaApp {
    /// Open document tabs (`v1.0` multi-tab).
    pub(crate) tabs: Vec<DocumentTab>,
    /// Index of the currently active tab in `tabs`.
    pub(crate) active_tab: usize,
    /// Stack of recently closed disk paths for `Ctrl+Shift+T`.
    pub(crate) closed_tabs: Vec<PathBuf>,
    /// Active workspace folder root, if detected.
    pub(crate) workspace_root: Option<PathBuf>,
    /// Cached workspace Markdown files and directories.
    pub(crate) workspace_files: Vec<WorkspaceEntry>,
    /// Collapsed directory paths inside the workspace sidebar.
    pub(crate) collapsed_dirs: HashSet<PathBuf>,
    /// Active UI mode.
    pub(crate) mode: AppMode,
    /// Active Light/Dark theme.
    pub(crate) theme: ThemeMode,
    /// Active resolved runtime UI locale (`En`, `Ko`, `Ja`, `ZhCn`).
    pub(crate) locale: Locale,
    /// Whether the workspace file tree sidebar is visible.
    pub(crate) show_sidebar: bool,
    /// Whether the TOC sidebar is visible.
    pub(crate) show_toc: bool,
    /// Whether the Phase 0 IME Spike toolbar button is shown (`--debug-ime`).
    pub(crate) show_ime_spike_button: bool,
    /// Active secondary toolbar beneath the top bar.
    pub(crate) top_bar: ActiveTopBar,
    /// Active anchored popup menu (`HamburgerMenu`, `TabOverflowMenu`, `WidthMenu`).
    pub(crate) popup: PopupOverlay,
    /// Active modal overlay (`QuickOpen`, `Lightbox`, `Settings`, `UnsavedConfirm`).
    pub(crate) modal: ModalOverlay,
    /// Measured tab-bar dimensions for overflow `"..."` detection.
    pub(crate) tab_bar_metrics: TabBarMetrics,
    /// Main window ID captured on `WindowOpened`.
    pub(crate) window_id: Option<iced::window::Id>,
    /// Active search query.
    pub(crate) search_query: String,
    /// Active replacement string (`Ctrl+H`).
    pub(crate) replace_query: String,
    /// User configuration loaded from `AppConfig`.
    pub(crate) config: AppConfig,
    /// Resolved active sans/mono font family handles.
    pub(crate) active_fonts: ActiveFonts,
    /// Tracks font folders / user font directory already submitted to `iced::font::load`.
    pub(crate) loaded_font_keys: HashSet<String>,
    /// Editable custom prose font family input.
    pub(crate) custom_prose_input: String,
    /// Editable custom mono font family input.
    pub(crate) custom_mono_input: String,
    /// Editable image assets directory input.
    pub(crate) assets_dir_input: String,
    /// Whether config edits persist to disk (disabled in headless `ui-capture`).
    pub(crate) persist_config: ConfigPersistence,
    /// Background Mermaid / LaTeX / image worker pool.
    pub(crate) pool: RenderWorkerPool,
    /// Pure-Rust `syntect` highlighter.
    pub(crate) highlighter: SyntectHighlighter,
    /// Cached async render handles/fallbacks keyed by `RenderAssetKey`.
    pub(crate) assets: HashMap<RenderAssetKey, CachedAsset>,
    /// Transient status bar toast message.
    pub(crate) status_toast: Option<String>,
    /// Phase 0 Spike A Korean 2-beolsik IME test input value.
    pub(crate) ime_spike_text: String,
}

impl std::fmt::Debug for PennaApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PennaApp")
            .field("tabs", &self.tabs.len())
            .field("active_tab", &self.active_tab)
            .field("mode", &self.mode)
            .field("theme", &self.theme)
            .field("assets_len", &self.assets.len())
            .finish_non_exhaustive()
    }
}

impl PennaApp {
    /// Initializes `PennaApp` from an optional CLI path (file or folder).
    pub fn boot(initial_path: Option<PathBuf>) -> (Self, Task<Message>) {
        Self::boot_with_options(initial_path, false)
    }

    /// Initializes `PennaApp` with explicit startup options (`--debug-ime`).
    pub fn boot_with_options(
        initial_path: Option<PathBuf>,
        debug_ime: bool,
    ) -> (Self, Task<Message>) {
        let config = AppConfig::default_config_path()
            .and_then(|p| AppConfig::load_from(&p).ok())
            .unwrap_or_default();

        let startup = resolve_startup_state(initial_path, &config);
        let workspace_files = startup
            .workspace_root
            .as_deref()
            .and_then(|root| scan_workspace_markdown(root).ok())
            .unwrap_or_default();

        let initial_theme = resolve_initial_theme(config.theme);
        let locale = resolve_locale(config.language);
        let active_fonts = ActiveFonts::from_config(&config);
        let custom_prose_input = config.prose_font.clone();
        let custom_mono_input = config.mono_font.clone();
        let assets_dir_input = config.assets_dir.clone();

        let mut app = Self {
            tabs: vec![startup.initial_tab],
            active_tab: 0,
            closed_tabs: Vec::new(),
            workspace_root: startup.workspace_root,
            workspace_files,
            collapsed_dirs: HashSet::new(),
            mode: startup.mode,
            theme: initial_theme,
            locale,
            show_sidebar: startup.show_sidebar,
            show_toc: true,
            show_ime_spike_button: debug_ime,
            top_bar: ActiveTopBar::None,
            popup: PopupOverlay::None,
            modal: ModalOverlay::None,
            tab_bar_metrics: TabBarMetrics::default(),
            window_id: None,
            search_query: String::new(),
            replace_query: String::new(),
            config,
            active_fonts,
            loaded_font_keys: HashSet::new(),
            custom_prose_input,
            custom_mono_input,
            assets_dir_input,
            persist_config: ConfigPersistence::Enabled,
            pool: RenderWorkerPool::new(2, DEFAULT_CACHE_BUDGET_BYTES),
            highlighter: SyntectHighlighter::new(),
            assets: HashMap::new(),
            status_toast: None,
            ime_spike_text: "한글 IME 테스트: 가나다라".to_string(),
        };
        app.queue_rich_assets();
        let font_task = app.load_missing_active_fonts(true);
        (app, font_task)
    }

    /// Returns the static UI translation catalog for the active runtime locale.
    pub(crate) const fn tr(&self) -> &'static UiStrings {
        ui_strings(self.locale)
    }

    /// Returns a shared reference to the currently active `DocumentTab`.
    pub(crate) fn tab(&self) -> &DocumentTab {
        &self.tabs[self.active_tab.min(self.tabs.len().saturating_sub(1))]
    }

    /// Returns a mutable reference to the currently active `DocumentTab`.
    pub(crate) fn tab_mut(&mut self) -> &mut DocumentTab {
        let idx = self.active_tab.min(self.tabs.len().saturating_sub(1));
        &mut self.tabs[idx]
    }

    /// Processes a single UI, background, or keyboard message.
    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Tick => {
                self.poll_background();
                Task::none()
            }
            core_msg @ (Message::SwitchMode(_)
            | Message::ToggleTheme
            | Message::ToggleToc
            | Message::ToggleCheckbox(_)
            | Message::CopyCode(_, _)
            | Message::CarouselStep { .. }
            | Message::EditorAction(_)
            | Message::InsertSnippet(_)
            | Message::OpenLink(_)
            | Message::JumpToOffset(_)
            | Message::ImeSpikeInputChanged(_)) => self.handle_core_view_message(core_msg),
            save_msg @ (Message::SaveDocument
            | Message::SaveDocumentAs
            | Message::SaveAsDialogPicked(_)
            | Message::ReloadFromDisk
            | Message::KeepLocalEdits) => self.handle_save_and_conflict_message(save_msg),
            tab_msg @ (Message::NewTab
            | Message::SelectTab(_)
            | Message::CloseTab(_)
            | Message::ReopenClosedTab
            | Message::ToggleSidebar
            | Message::OpenWorkspaceFile(_)
            | Message::OpenFileDialog
            | Message::FileDialogPicked(_)
            | Message::OpenFolderDialog
            | Message::FolderDialogPicked(_)
            | Message::OpenWorkspaceFolder(_)
            | Message::RefreshWorkspace
            | Message::ToggleWorkspaceDir(_)
            | Message::ShowWelcome
            | Message::FileDropped(_)
            | Message::OpenQuickOpen
            | Message::QuickOpenQueryChanged(_)
            | Message::QuickOpenSubmit
            | Message::OpenLightbox { .. }
            | Message::CloseModal) => self.handle_workspace_and_modal_message(tab_msg),
            close_msg @ (Message::ExportHtml
            | Message::ExportHtmlPicked(_)
            | Message::ExportPdf
            | Message::ExportPdfPicked(_)
            | Message::WindowCloseRequested(_)
            | Message::WindowResized(_)
            | Message::ConfirmCloseSave
            | Message::ConfirmCloseDiscard
            | Message::ConfirmCloseCancel) => self.handle_export_and_close_message(close_msg),
            search_msg @ (Message::ToggleSearch
            | Message::ToggleReplace
            | Message::SearchQueryChanged(_)
            | Message::ReplaceQueryChanged(_)
            | Message::ReplaceAllMatches) => self.handle_search_message(search_msg),
            live_msg @ (Message::StartLiveBlockEdit(_)
            | Message::LiveBlockAction(_)
            | Message::CommitLiveBlockEdit
            | Message::CancelLiveBlockEdit
            | Message::LiveTableAddRow
            | Message::LiveTableAddCol
            | Message::LiveTableFormat) => self.handle_live_message(live_msg),
            font_msg @ (Message::SelectProseFont(_)
            | Message::SelectMonoFont(_)
            | Message::CustomProseInputChanged(_)
            | Message::CustomMonoInputChanged(_)
            | Message::ApplyCustomProseFont
            | Message::ApplyCustomMonoFont
            | Message::AdjustFontSize(_)
            | Message::SetReadableWidth(_)
            | Message::ToggleCodeLineNumbers
            | Message::FontLoaded(_)) => self.handle_font_message(font_msg),
            win_msg @ (Message::TabBarWheelScrolled(_)
            | Message::TabBarScrolled(_)
            | Message::ToggleTabOverflowMenu
            | Message::ToggleHamburgerMenu
            | Message::ToggleWidthMenu
            | Message::ClosePopup
            | Message::WindowOpened(_)
            | Message::WindowDragStart
            | Message::WindowMinimize
            | Message::WindowToggleMaximize
            | Message::WindowDragResize(_)
            | Message::RequestAppClose) => self.handle_window_and_popup_message(&win_msg),
            set_msg @ (Message::OpenSettings
            | Message::OpenSettingsSection(_)
            | Message::SelectSettingsSection(_)
            | Message::SetLanguage(_)
            | Message::SetThemeSetting(_)
            | Message::SetTitlebarStyle(_)
            | Message::SetTabScrollbarMode(_)
            | Message::AdjustLineHeight(_)
            | Message::AssetsDirInputChanged(_)
            | Message::ApplyAssetsDir
            | Message::ClearRecentHistory) => self.handle_settings_message(set_msg),
            Message::KeyboardShortcut(key, modifiers) => self.handle_shortcut(&key, modifiers),
        }
    }

    fn handle_core_view_message(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::SwitchMode(mode) => {
                if mode != AppMode::Live {
                    self.tab_mut().cancel_block_edit();
                }
                self.mode = mode;
                Task::none()
            }
            Message::ToggleTheme => {
                self.toggle_theme();
                Task::none()
            }
            Message::ToggleToc => {
                self.popup = PopupOverlay::None;
                self.show_toc = !self.show_toc;
                Task::none()
            }
            Message::ToggleCheckbox(span) => {
                self.handle_checkbox_toggle(span);
                Task::none()
            }
            Message::CopyCode(id, code) => {
                self.tab_mut().copied_block_id = Some(id);
                self.status_toast = Some(self.tr().toast_copied_code.to_string());
                clipboard::write(code)
            }
            Message::CarouselStep {
                block_id,
                delta,
                total,
            } => self.step_carousel(block_id, delta, total),
            Message::EditorAction(action) => self.perform_editor_action(action),
            Message::InsertSnippet(cmd) => {
                self.insert_snippet(cmd);
                Task::none()
            }
            Message::OpenLink(url) => self.handle_open_link(&url),
            Message::JumpToOffset(offset) => self.scroll_to_byte_offset(offset),
            Message::ImeSpikeInputChanged(text) => {
                self.ime_spike_text = text;
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn toggle_theme(&mut self) {
        self.theme = match self.theme {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        self.config.theme = match self.theme {
            ThemeMode::Light => ThemeSetting::Light,
            ThemeMode::Dark => ThemeSetting::Dark,
        };
        self.save_config_if_enabled();
        self.queue_rich_assets();
    }

    fn insert_snippet(&mut self, cmd: SlashCommand) {
        let snippet = Arc::new(cmd.snippet().to_string());
        self.tab_mut()
            .editor_content
            .perform(text_editor::Action::Edit(text_editor::Edit::Paste(snippet)));
        let updated = self.tab().editor_content.text();
        self.apply_source_change(&updated);
    }

    fn handle_save_and_conflict_message(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::SaveDocument => self.handle_save_document(),
            Message::SaveDocumentAs => self.launch_save_as_dialog(),
            Message::SaveAsDialogPicked(picked) => {
                if let Some(path) = picked {
                    self.save_active_tab_as(&path);
                }
                Task::none()
            }
            Message::ReloadFromDisk => {
                if let Some(disk_text) = self.tab_mut().conflict_disk_content.take() {
                    let toast = self.tr().toast_reloaded;
                    self.reload_buffer(&disk_text, toast);
                }
                Task::none()
            }
            Message::KeepLocalEdits => {
                self.tab_mut().conflict_disk_content = None;
                self.status_toast = Some(self.tr().toast_kept_local.to_string());
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn handle_workspace_and_modal_message(&mut self, msg: Message) -> Task<Message> {
        self.popup = PopupOverlay::None;
        match msg {
            Message::NewTab => {
                self.open_new_scratch_tab();
                Task::none()
            }
            Message::SelectTab(idx) => {
                if idx < self.tabs.len() {
                    self.active_tab = idx;
                    self.queue_rich_assets();
                    self.refresh_search_matches();
                }
                Task::none()
            }
            Message::CloseTab(idx) => {
                self.close_tab(idx);
                Task::none()
            }
            Message::ReopenClosedTab => {
                if let Some(path) = self.closed_tabs.pop() {
                    self.open_file_in_tab(&path);
                }
                Task::none()
            }
            Message::ToggleSidebar => {
                self.toggle_sidebar();
                Task::none()
            }
            Message::OpenWorkspaceFile(path) => {
                self.modal = ModalOverlay::None;
                self.open_file_in_tab(&path);
                Task::none()
            }
            Message::OpenFileDialog => {
                let t = self.tr();
                Task::perform(
                    pick_markdown_file(
                        self.workspace_root.clone(),
                        t.dialog_open_markdown,
                        t.dialog_markdown_filter,
                    ),
                    Message::FileDialogPicked,
                )
            }
            Message::FileDialogPicked(picked) => {
                if let Some(path) = picked {
                    self.open_file_in_tab(&path);
                }
                Task::none()
            }
            Message::OpenFolderDialog => Task::perform(
                pick_workspace_folder(self.workspace_root.clone(), self.tr().dialog_open_workspace),
                Message::FolderDialogPicked,
            ),
            Message::FolderDialogPicked(picked) => {
                if let Some(dir) = picked {
                    self.open_workspace_folder(&dir);
                }
                Task::none()
            }
            Message::OpenWorkspaceFolder(dir) => {
                self.open_workspace_folder(&dir);
                Task::none()
            }
            Message::RefreshWorkspace => {
                self.refresh_workspace_files();
                Task::none()
            }
            Message::ToggleWorkspaceDir(dir) => {
                if !self.collapsed_dirs.remove(&dir) {
                    self.collapsed_dirs.insert(dir);
                }
                Task::none()
            }
            Message::ShowWelcome => {
                self.mode = AppMode::Welcome;
                Task::none()
            }
            Message::FileDropped(path) => {
                self.handle_file_dropped(&path);
                Task::none()
            }
            Message::OpenQuickOpen => {
                self.open_quick_open_modal();
                Task::none()
            }
            Message::QuickOpenQueryChanged(query) => {
                self.modal = ModalOverlay::QuickOpen { query };
                Task::none()
            }
            Message::QuickOpenSubmit => {
                if let ModalOverlay::QuickOpen { query } = &self.modal
                    && let Some(best) = self.best_quick_open_match(query)
                {
                    self.modal = ModalOverlay::None;
                    self.open_file_in_tab(&best);
                }
                Task::none()
            }
            Message::OpenLightbox { title, key_source } => {
                self.open_lightbox(&title, &key_source);
                Task::none()
            }
            Message::CloseModal => {
                self.modal = ModalOverlay::None;
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn handle_export_and_close_message(&mut self, msg: Message) -> Task<Message> {
        self.popup = PopupOverlay::None;
        match msg {
            Message::ExportHtml => self.launch_export_dialog("html"),
            Message::ExportHtmlPicked(picked) => {
                if let Some(path) = picked {
                    self.export_active_html_to(&path);
                }
                Task::none()
            }
            Message::ExportPdf => self.launch_export_dialog("pdf"),
            Message::ExportPdfPicked(picked) => {
                if let Some(path) = picked {
                    self.export_active_pdf_to(&path);
                }
                Task::none()
            }
            Message::WindowCloseRequested(id) => self.handle_window_close_requested(id),
            Message::WindowResized(size) => {
                self.config.window_width = clamp_dimension(size.width, 800, 7680);
                self.config.window_height = clamp_dimension(size.height, 520, 4320);
                Task::none()
            }
            Message::ConfirmCloseSave => self.handle_confirm_close_save(),
            Message::ConfirmCloseDiscard => self.handle_confirm_close_discard(),
            Message::ConfirmCloseCancel => {
                self.modal = ModalOverlay::None;
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn open_new_scratch_tab(&mut self) {
        if self.mode == AppMode::Welcome
            && self.tabs.len() == 1
            && self.tabs[0].file_path.is_none()
            && !self.tabs[0].buffer.is_dirty()
        {
            self.tabs[0] = DocumentTab::from_text(None, "# New Document\n\n", None);
            self.active_tab = 0;
        } else {
            self.tabs
                .push(DocumentTab::from_text(None, "# New Document\n\n", None));
            self.active_tab = self.tabs.len() - 1;
        }
        if self.mode == AppMode::Welcome {
            self.mode = AppMode::Split;
        }
        self.queue_rich_assets();
    }

    fn toggle_sidebar(&mut self) {
        self.show_sidebar = !self.show_sidebar;
        if self.show_sidebar
            && let Some(root) = self.workspace_root.as_deref()
            && let Ok(entries) = scan_workspace_markdown(root)
        {
            self.workspace_files = entries;
        }
    }

    fn open_quick_open_modal(&mut self) {
        if let Some(root) = self.workspace_root.as_deref()
            && self.workspace_files.is_empty()
            && let Ok(entries) = scan_workspace_markdown(root)
        {
            self.workspace_files = entries;
        }
        self.modal = ModalOverlay::QuickOpen {
            query: String::new(),
        };
    }

    fn handle_search_message(&mut self, msg: Message) -> Task<Message> {
        self.popup = PopupOverlay::None;
        match msg {
            Message::ToggleSearch => {
                self.top_bar = match self.top_bar {
                    ActiveTopBar::Search { .. } => ActiveTopBar::None,
                    ActiveTopBar::None => ActiveTopBar::Search {
                        show_replace: false,
                    },
                };
                self.refresh_search_matches();
                Task::none()
            }
            Message::ToggleReplace => {
                let next_replace = match self.top_bar {
                    ActiveTopBar::Search { show_replace } => !show_replace,
                    ActiveTopBar::None => true,
                };
                self.top_bar = ActiveTopBar::Search {
                    show_replace: next_replace,
                };
                self.refresh_search_matches();
                Task::none()
            }
            Message::SearchQueryChanged(query) => {
                self.search_query = query;
                self.refresh_search_matches();
                Task::none()
            }
            Message::ReplaceQueryChanged(rep) => {
                self.replace_query = rep;
                Task::none()
            }
            Message::ReplaceAllMatches => {
                if !self.search_query.is_empty() {
                    let q = self.search_query.clone();
                    let r = self.replace_query.clone();
                    let count = replace_all_in_buffer(
                        &mut self.tab_mut().buffer,
                        &q,
                        &r,
                        SearchOptions::default(),
                    );
                    let updated = self.tab().buffer.text();
                    self.tab_mut().editor_content = text_editor::Content::with_text(&updated);
                    self.tab_mut().doc = parse_document(&updated);
                    self.queue_rich_assets();
                    self.refresh_search_matches();
                    self.status_toast = Some(self.locale.toast_replaced(count));
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn handle_live_message(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::StartLiveBlockEdit(idx) => {
                self.tab_mut().start_block_edit(idx);
                Task::none()
            }
            Message::LiveBlockAction(action) => {
                self.tab_mut().block_editor_content.perform(action);
                Task::none()
            }
            Message::CommitLiveBlockEdit => {
                if self.tab_mut().commit_block_edit() {
                    self.queue_rich_assets();
                    self.refresh_search_matches();
                }
                Task::none()
            }
            Message::CancelLiveBlockEdit => {
                self.tab_mut().cancel_block_edit();
                Task::none()
            }
            Message::LiveTableAddRow => {
                let toast = self.tr().toast_added_row;
                self.transform_live_table(add_table_row, toast);
                Task::none()
            }
            Message::LiveTableAddCol => {
                let toast = self.tr().toast_added_col;
                self.transform_live_table(add_table_column, toast);
                Task::none()
            }
            Message::LiveTableFormat => {
                let toast = self.tr().toast_formatted_table;
                self.transform_live_table(format_markdown_table, toast);
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn transform_live_table(&mut self, op: fn(&str) -> Option<String>, toast: &str) {
        let current = self.tab().block_editor_content.text();
        if let Some(updated) = op(&current) {
            self.tab_mut().block_editor_content = text_editor::Content::with_text(&updated);
            self.status_toast = Some(toast.to_string());
        }
    }

    fn handle_font_message(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::SelectProseFont(font_name) => self.apply_prose_font(&font_name),
            Message::SelectMonoFont(font_name) => self.apply_mono_font(&font_name),
            Message::CustomProseInputChanged(text) => {
                self.custom_prose_input = text;
                Task::none()
            }
            Message::CustomMonoInputChanged(text) => {
                self.custom_mono_input = text;
                Task::none()
            }
            Message::ApplyCustomProseFont => {
                let target = self.custom_prose_input.clone();
                self.apply_prose_font(&target)
            }
            Message::ApplyCustomMonoFont => {
                let target = self.custom_mono_input.clone();
                self.apply_mono_font(&target)
            }
            Message::AdjustFontSize(delta) => self.apply_font_size_delta(delta),
            Message::SetReadableWidth(width) => {
                self.popup = PopupOverlay::None;
                self.config.readable_width = width;
                self.save_config_if_enabled();
                self.status_toast = Some(self.locale.width_badge(width));
                Task::none()
            }
            Message::ToggleCodeLineNumbers => {
                self.config.show_code_line_numbers = !self.config.show_code_line_numbers;
                self.save_config_if_enabled();
                Task::none()
            }
            Message::FontLoaded(res) => {
                if let Err(err) = res {
                    self.status_toast =
                        Some(self.locale.toast_font_load_warning(&format!("{err:?}")));
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn handle_window_and_popup_message(&mut self, msg: &Message) -> Task<Message> {
        match *msg {
            Message::TabBarWheelScrolled(delta) => {
                let dx = match delta {
                    iced::mouse::ScrollDelta::Lines { x, y } => {
                        if x.abs() > 0.01 {
                            -x * 60.0
                        } else {
                            -y * 60.0
                        }
                    }
                    iced::mouse::ScrollDelta::Pixels { x, y } => {
                        if x.abs() > 0.01 {
                            -x
                        } else {
                            -y
                        }
                    }
                };
                scroll_by(tab_bar_scroll_id(), AbsoluteOffset { x: dx, y: 0.0 })
            }
            Message::TabBarScrolled(viewport) => {
                self.tab_bar_metrics = TabBarMetrics {
                    content_width: viewport.content_bounds().width,
                    viewport_width: viewport.bounds().width,
                };
                Task::none()
            }
            Message::ToggleTabOverflowMenu => {
                self.popup = if self.popup == PopupOverlay::TabOverflowMenu {
                    PopupOverlay::None
                } else {
                    PopupOverlay::TabOverflowMenu
                };
                Task::none()
            }
            Message::ToggleHamburgerMenu => {
                self.popup = if self.popup == PopupOverlay::HamburgerMenu {
                    PopupOverlay::None
                } else {
                    PopupOverlay::HamburgerMenu
                };
                Task::none()
            }
            Message::ToggleWidthMenu => {
                self.popup = if self.popup == PopupOverlay::WidthMenu {
                    PopupOverlay::None
                } else {
                    PopupOverlay::WidthMenu
                };
                Task::none()
            }
            Message::ClosePopup => {
                self.popup = PopupOverlay::None;
                Task::none()
            }
            Message::WindowOpened(id) => {
                self.window_id = Some(id);
                Task::none()
            }
            Message::WindowDragStart => self.window_id.map_or_else(Task::none, iced::window::drag),
            Message::WindowMinimize => self
                .window_id
                .map_or_else(Task::none, |id| iced::window::minimize(id, true)),
            Message::WindowToggleMaximize => self
                .window_id
                .map_or_else(Task::none, iced::window::toggle_maximize),
            Message::WindowDragResize(dir) => self
                .window_id
                .map_or_else(Task::none, |id| iced::window::drag_resize(id, dir)),
            Message::RequestAppClose => {
                self.popup = PopupOverlay::None;
                if let Some(id) = self.window_id {
                    self.handle_window_close_requested(id)
                } else {
                    Task::none()
                }
            }
            _ => Task::none(),
        }
    }

    fn handle_settings_message(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::OpenSettings => {
                self.popup = PopupOverlay::None;
                self.modal = ModalOverlay::Settings {
                    section: SettingsSection::Appearance,
                };
                Task::none()
            }
            Message::OpenSettingsSection(section) => {
                self.popup = PopupOverlay::None;
                self.modal = ModalOverlay::Settings { section };
                Task::none()
            }
            Message::SelectSettingsSection(section) => {
                self.modal = ModalOverlay::Settings { section };
                Task::none()
            }
            Message::SetLanguage(setting) => {
                self.config.language = setting;
                self.locale = resolve_locale(setting);
                self.save_config_if_enabled();
                self.status_toast = Some(self.locale.toast_language(setting));
                Task::none()
            }
            Message::SetThemeSetting(setting) => {
                self.config.theme = setting;
                self.theme = resolve_initial_theme(setting);
                self.save_config_if_enabled();
                self.queue_rich_assets();
                Task::none()
            }
            Message::SetTitlebarStyle(style) => {
                if self.config.titlebar_style == style {
                    return Task::none();
                }
                self.config.titlebar_style = style;
                self.save_config_if_enabled();
                self.status_toast = Some(self.locale.toast_titlebar(style));
                self.window_id
                    .map_or_else(Task::none, iced::window::toggle_decorations)
            }
            Message::SetTabScrollbarMode(mode) => {
                self.config.tab_scrollbar = mode;
                self.save_config_if_enabled();
                self.status_toast = Some(self.locale.toast_tab_scrollbar(mode));
                Task::none()
            }
            Message::AdjustLineHeight(delta) => {
                let next = ((self.config.line_height + delta) * 10.0).round() / 10.0;
                self.config.line_height = next.clamp(1.5, 1.9);
                self.save_config_if_enabled();
                self.status_toast = Some(self.locale.toast_line_height(self.config.line_height));
                Task::none()
            }
            Message::AssetsDirInputChanged(val) => {
                self.assets_dir_input = val;
                Task::none()
            }
            Message::ApplyAssetsDir => {
                let trimmed = self.assets_dir_input.trim();
                self.config.assets_dir = if trimmed.is_empty() {
                    "assets".to_string()
                } else {
                    trimmed.to_string()
                };
                self.assets_dir_input.clone_from(&self.config.assets_dir);
                self.save_config_if_enabled();
                self.status_toast = Some(self.locale.toast_assets_folder(&self.config.assets_dir));
                Task::none()
            }
            Message::ClearRecentHistory => {
                self.config.recent_workspaces.clear();
                self.config.recent_files.clear();
                self.save_config_if_enabled();
                self.status_toast = Some(self.tr().toast_cleared_history.to_string());
                Task::none()
            }
            _ => Task::none(),
        }
    }

    /// Returns whether the top tab bar has overflowed its viewport width.
    pub(crate) fn is_tab_bar_overflowing(&self) -> bool {
        self.tab_bar_metrics.content_width > self.tab_bar_metrics.viewport_width + 2.0
            || self.tabs.len() >= 6
    }

    /// Enables or disables persisting `AppConfig` changes to `%APPDATA%\Penna\config.toml`.
    pub fn set_persist_config(&mut self, enabled: bool) {
        self.persist_config = if enabled {
            ConfigPersistence::Enabled
        } else {
            ConfigPersistence::Disabled
        };
    }

    /// Returns the default sans-serif `iced::Font` for the active configuration.
    pub fn active_sans_font(&self) -> iced::Font {
        self.active_fonts.sans()
    }

    /// Collects all `.ttf`/`.otf` bytes needed for the active fonts and user custom font directory.
    pub fn active_font_bytes(&self) -> Vec<Cow<'static, [u8]>> {
        let mut out = load_preset_font_bytes(&self.config.prose_font);
        if preset_folder_key(&self.config.mono_font) != preset_folder_key(&self.config.prose_font) {
            out.extend(load_preset_font_bytes(&self.config.mono_font));
        }
        out.extend(load_user_custom_font_bytes());
        out
    }

    /// Returns the index of the first `BlockKind::Table` in the active tab, if any.
    pub fn first_table_block_index(&self) -> Option<usize> {
        self.tab()
            .doc
            .blocks
            .iter()
            .position(|b| matches!(b.kind, BlockKind::Table { .. }))
    }

    /// Returns whether the active theme is Dark mode.
    pub fn is_dark(&self) -> bool {
        self.theme == ThemeMode::Dark
    }

    /// Polls background render workers until all pending assets settle or `timeout` elapses.
    pub fn wait_for_pending_assets(&mut self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        loop {
            self.poll_background();
            let has_pending = self
                .assets
                .values()
                .any(|asset| matches!(asset, CachedAsset::Pending));
            if !has_pending || Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    /// Looks up a cached Mermaid, Math, or local image asset by raw content and kind.
    pub(crate) fn lookup_asset(&self, kind: AssetKind, source: &str) -> Option<&CachedAsset> {
        let key = self.make_asset_key(kind, source);
        self.assets.get(&key)
    }

    /// Returns whether the `/` slash-menu guard allows opening in the current editor state.
    pub(crate) fn slash_guard_ready(&self) -> bool {
        should_trigger_slash_menu(&self.tab().buffer)
    }

    pub(crate) fn best_quick_open_match(&self, query: &str) -> Option<PathBuf> {
        let mut hits: Vec<(i32, &WorkspaceEntry)> = self
            .workspace_files
            .iter()
            .filter(|e| !e.is_dir)
            .filter_map(|e| fuzzy_score(query, &e.rel_path).map(|s| (s, e)))
            .collect();
        hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.rel_path.cmp(&b.1.rel_path)));
        hits.first().map(|(_, e)| e.path.clone())
    }

    fn open_file_in_tab(&mut self, path: &Path) {
        let clean = normalize_display_path(path);
        if let Some(existing) = self
            .tabs
            .iter()
            .position(|t| t.file_path.as_deref() == Some(clean.as_path()))
        {
            self.active_tab = existing;
            if self.mode == AppMode::Welcome {
                self.mode = AppMode::Reader;
            }
            self.queue_rich_assets();
            return;
        }
        match DocumentTab::from_path(clean.clone()) {
            Ok(tab) => {
                if self.mode == AppMode::Welcome
                    && self.tabs.len() == 1
                    && self.tabs[0].file_path.is_none()
                    && !self.tabs[0].buffer.is_dirty()
                {
                    self.tabs[0] = tab;
                    self.active_tab = 0;
                } else {
                    self.tabs.push(tab);
                    self.active_tab = self.tabs.len() - 1;
                }
                if self.mode == AppMode::Welcome {
                    self.mode = AppMode::Reader;
                }
                if self.workspace_root.is_none()
                    && let Some(parent) = clean.parent()
                {
                    self.workspace_root = Some(parent.to_path_buf());
                    self.workspace_files = scan_workspace_markdown(parent).unwrap_or_default();
                }
                self.config.record_recent_file(clean.clone());
                self.save_config_if_enabled();
                self.queue_rich_assets();
                self.refresh_search_matches();
                self.status_toast = Some(self.locale.toast_opened(&clean.display().to_string()));
            }
            Err(err) => {
                self.status_toast = Some(self.locale.toast_open_failed(&err));
            }
        }
    }

    fn open_workspace_folder(&mut self, dir: &Path) {
        let clean = normalize_display_path(dir);
        if !clean.is_dir() {
            self.status_toast = Some(
                self.locale
                    .toast_folder_not_found(&clean.display().to_string()),
            );
            return;
        }
        self.workspace_root = Some(clean.clone());
        self.collapsed_dirs.clear();
        self.workspace_files = scan_workspace_markdown(&clean).unwrap_or_default();
        self.show_sidebar = true;
        self.config.record_recent_workspace(clean.clone());
        self.save_config_if_enabled();

        if self.mode == AppMode::Welcome
            && let Some(first_file) = self
                .workspace_files
                .iter()
                .find(|entry| !entry.is_dir)
                .map(|entry| entry.path.clone())
        {
            self.open_file_in_tab(&first_file);
            return;
        }

        self.status_toast = Some(self.locale.toast_workspace(&clean.display().to_string()));
    }

    fn refresh_workspace_files(&mut self) {
        let Some(root) = self.workspace_root.as_deref() else {
            self.status_toast = Some(self.tr().toast_no_workspace.to_string());
            return;
        };
        match scan_workspace_markdown(root) {
            Ok(entries) => {
                self.workspace_files = entries;
                self.status_toast = Some(self.tr().toast_refreshed.to_string());
            }
            Err(err) => {
                self.status_toast = Some(self.locale.toast_refresh_failed(&err.to_string()));
            }
        }
    }

    fn close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        if self.tabs[idx].buffer.is_dirty() {
            self.modal = ModalOverlay::UnsavedConfirm(PendingClose::Tab(idx));
            return;
        }
        self.force_close_tab(idx);
    }

    fn force_close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        if self.tabs.len() == 1 {
            if let Some(path) = self.tabs[0].file_path.clone() {
                self.closed_tabs.push(path);
            }
            self.tabs[0] = DocumentTab::from_text(None, "# Penna\n\n", None);
            self.active_tab = 0;
            self.mode = AppMode::Welcome;
            self.queue_rich_assets();
            return;
        }
        let removed = self.tabs.remove(idx);
        if let Some(path) = removed.file_path {
            self.closed_tabs.push(path);
        }
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.queue_rich_assets();
    }

    fn handle_window_close_requested(&mut self, id: iced::window::Id) -> Task<Message> {
        self.save_config_if_enabled();
        if self.tabs.iter().any(|t| t.buffer.is_dirty()) {
            self.modal = ModalOverlay::UnsavedConfirm(PendingClose::Window(id));
            return Task::none();
        }
        iced::window::close(id)
    }

    fn handle_confirm_close_discard(&mut self) -> Task<Message> {
        let pending = match std::mem::replace(&mut self.modal, ModalOverlay::None) {
            ModalOverlay::UnsavedConfirm(pending) => pending,
            other => {
                self.modal = other;
                return Task::none();
            }
        };
        match pending {
            PendingClose::Tab(idx) => {
                self.force_close_tab(idx);
                Task::none()
            }
            PendingClose::Window(id) => iced::window::close(id),
        }
    }

    fn handle_confirm_close_save(&mut self) -> Task<Message> {
        let pending = match std::mem::replace(&mut self.modal, ModalOverlay::None) {
            ModalOverlay::UnsavedConfirm(pending) => pending,
            other => {
                self.modal = other;
                return Task::none();
            }
        };
        match pending {
            PendingClose::Tab(idx) => {
                if idx >= self.tabs.len() {
                    return Task::none();
                }
                if self.tabs[idx].file_path.is_some() {
                    if let Err(err) = self.tabs[idx].save_to_disk() {
                        self.status_toast = Some(err);
                        return Task::none();
                    }
                    self.force_close_tab(idx);
                    Task::none()
                } else {
                    self.active_tab = idx;
                    self.launch_save_as_dialog()
                }
            }
            PendingClose::Window(id) => {
                let mut missing_path_idx = None;
                for (idx, tab) in self.tabs.iter_mut().enumerate() {
                    if !tab.buffer.is_dirty() {
                        continue;
                    }
                    if tab.file_path.is_some() {
                        if let Err(err) = tab.save_to_disk() {
                            self.status_toast = Some(err);
                            return Task::none();
                        }
                    } else if missing_path_idx.is_none() {
                        missing_path_idx = Some(idx);
                    }
                }
                if let Some(idx) = missing_path_idx {
                    self.active_tab = idx;
                    self.launch_save_as_dialog()
                } else {
                    iced::window::close(id)
                }
            }
        }
    }

    fn handle_open_link(&mut self, url: &str) -> Task<Message> {
        if let Some(slug) = url.strip_prefix('#') {
            if let Some(item) = self.tab().doc.toc.iter().find(|t| t.slug == slug) {
                let offset = item.source_span.start;
                return self.scroll_to_byte_offset(offset);
            }
            self.status_toast = Some(self.locale.toast_anchor_not_found(slug));
            return Task::none();
        }
        if url.starts_with("http://") || url.starts_with("https://") {
            #[cfg(windows)]
            {
                let _ = std::process::Command::new("cmd")
                    .args(["/C", "start", "", url])
                    .spawn();
            }
            self.status_toast = Some(self.locale.toast_opened_browser(url));
            return Task::none();
        }
        if Path::new(url).extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown")
        }) {
            let resolved = self.resolve_relative_path(url);
            if resolved.exists() {
                self.open_file_in_tab(&resolved);
            } else {
                self.status_toast = Some(self.locale.toast_missing_file(url));
            }
            return Task::none();
        }
        self.status_toast = Some(self.locale.toast_link(url));
        Task::none()
    }

    fn handle_file_dropped(&mut self, path: &Path) {
        if path.is_dir() {
            self.open_workspace_folder(path);
            return;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);
        match ext.as_deref() {
            Some("md" | "markdown") => self.open_file_in_tab(path),
            Some(img_ext @ ("png" | "jpg" | "jpeg" | "webp" | "gif" | "svg")) => {
                let Some(doc_path) = self.tab().file_path.clone() else {
                    self.status_toast = Some(self.tr().toast_save_before_drop.to_string());
                    return;
                };
                let Ok(bytes) = std::fs::read(path) else {
                    self.status_toast = Some(self.tr().toast_read_image_failed.to_string());
                    return;
                };
                match save_asset_image(&doc_path, &self.config.assets_dir, img_ext, &bytes) {
                    Ok(saved) => {
                        let md_img = format!("\n![image]({})\n", saved.markdown_rel_path);
                        let updated = format!("{}{md_img}", self.tab().buffer.text());
                        self.tab_mut().editor_content = text_editor::Content::with_text(&updated);
                        self.apply_source_change(&updated);
                        self.status_toast = Some(self.locale.toast_saved(&saved.markdown_rel_path));
                    }
                    Err(err) => {
                        self.status_toast =
                            Some(self.locale.toast_asset_save_failed(&err.to_string()));
                    }
                }
            }
            _ => {
                self.status_toast = Some(
                    self.locale
                        .toast_unsupported_drop(&path.display().to_string()),
                );
            }
        }
    }

    fn open_lightbox(&mut self, title: &str, key_source: &str) {
        let resolved = self.resolve_relative_path(key_source);
        let is_svg = resolved
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
        if let Ok(bytes) = std::fs::read(&resolved)
            && let Ok(img) =
                decode_image_bytes(&bytes, is_svg, &SvgRasterizer::new(), 1920, 1.5, true)
            && let Some(handle) = rgba_to_iced_handle(&img)
        {
            self.modal = ModalOverlay::Lightbox {
                title: title.to_string(),
                handle,
                width: img.width,
                height: img.height,
            };
            return;
        }
        if let Some(CachedAsset::Ready { handle, width }) =
            self.lookup_asset(AssetKind::LocalImage, key_source)
        {
            self.modal = ModalOverlay::Lightbox {
                title: title.to_string(),
                handle: handle.clone(),
                width: *width,
                height: (*width * 3) / 4,
            };
        }
    }

    fn launch_export_dialog(&self, ext: &str) -> Task<Message> {
        let dir = self
            .tab()
            .file_path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| self.workspace_root.clone());
        let stem = self
            .tab()
            .file_path
            .as_deref()
            .and_then(Path::file_stem)
            .map_or_else(
                || "penna-export".to_string(),
                |s| s.to_string_lossy().into_owned(),
            );
        let suggested = format!("{stem}.{ext}");
        let t = self.tr();
        match ext {
            "html" => Task::perform(
                save_export_file(dir, suggested, t.dialog_html_filter, "html"),
                Message::ExportHtmlPicked,
            ),
            "pdf" => Task::perform(
                save_export_file(dir, suggested, t.dialog_pdf_filter, "pdf"),
                Message::ExportPdfPicked,
            ),
            _ => Task::none(),
        }
    }

    fn export_active_html_to(&mut self, out_path: &Path) {
        let clean = normalize_display_path(out_path);
        let doc = self.tab().doc.clone();
        let title = self.tab().title();
        let base_dir = self
            .tab()
            .file_path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf);
        let html = export_html(&doc, self.theme, &title, base_dir.as_deref());
        match atomic_write(&clean, html.as_bytes()) {
            Ok(_) => {
                self.status_toast = Some(
                    self.locale
                        .toast_exported_html(&clean.display().to_string()),
                );
            }
            Err(err) => {
                self.status_toast = Some(self.locale.toast_html_export_failed(&err.to_string()));
            }
        }
    }

    fn export_active_pdf_to(&mut self, out_path: &Path) {
        let clean = normalize_display_path(out_path);
        let doc = self.tab().doc.clone();
        let title = self.tab().title();
        let base_dir = self
            .tab()
            .file_path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf);
        match export_pdf(&doc, self.theme, &title, base_dir.as_deref()) {
            Ok(bytes) => match atomic_write(&clean, &bytes) {
                Ok(_) => {
                    self.status_toast =
                        Some(self.locale.toast_exported_pdf(&clean.display().to_string()));
                }
                Err(err) => {
                    self.status_toast = Some(self.locale.toast_pdf_write_failed(&err.to_string()));
                }
            },
            Err(err) => {
                self.status_toast = Some(self.locale.toast_pdf_export_failed(&err.to_string()));
            }
        }
    }

    fn scroll_to_byte_offset(&self, offset: usize) -> Task<Message> {
        let total = self.tab().buffer.len_bytes().max(1) as f32;
        let ratio = (offset as f32 / total).clamp(0.0, 1.0);
        snap_to(
            doc_scroll_id(),
            RelativeOffset {
                x: Some(0.0),
                y: Some(ratio),
            },
        )
    }

    fn resolve_relative_path(&self, raw: &str) -> PathBuf {
        let clean = raw.strip_prefix("file:///").unwrap_or(raw);
        let candidate = Path::new(clean);
        if candidate.is_absolute() {
            return candidate.to_path_buf();
        }
        if let Some(parent) = self.tab().file_path.as_deref().and_then(Path::parent) {
            return parent.join(candidate);
        }
        candidate.to_path_buf()
    }

    fn apply_prose_font(&mut self, raw: &str) -> Task<Message> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Task::none();
        }
        self.config.prose_font = trimmed.to_string();
        self.config = self.config.clone().sanitized();
        self.custom_prose_input.clone_from(&self.config.prose_font);
        self.active_fonts = ActiveFonts::from_config(&self.config);
        self.save_config_if_enabled();
        self.status_toast = Some(self.locale.toast_prose_font(&self.config.prose_font));
        self.load_missing_active_fonts(false)
    }

    fn apply_mono_font(&mut self, raw: &str) -> Task<Message> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Task::none();
        }
        self.config.mono_font = trimmed.to_string();
        self.config = self.config.clone().sanitized();
        self.custom_mono_input.clone_from(&self.config.mono_font);
        self.active_fonts = ActiveFonts::from_config(&self.config);
        self.save_config_if_enabled();
        self.status_toast = Some(self.locale.toast_code_font(&self.config.mono_font));
        self.load_missing_active_fonts(false)
    }

    fn apply_font_size_delta(&mut self, delta: i16) -> Task<Message> {
        let next = i32::from(self.config.font_size_px) + i32::from(delta);
        self.config.font_size_px = u16::try_from(next.clamp(14, 22)).unwrap_or(16);
        self.save_config_if_enabled();
        self.status_toast = Some(self.locale.toast_font_size(self.config.font_size_px));
        Task::none()
    }

    fn save_config_if_enabled(&self) {
        if self.persist_config == ConfigPersistence::Disabled {
            return;
        }
        if let Some(path) = AppConfig::default_config_path() {
            let _ = self.config.save_to(&path);
        }
    }

    fn load_missing_active_fonts(&mut self, include_user_dir: bool) -> Task<Message> {
        let mut tasks = Vec::new();
        let candidates = [
            self.config.prose_font.clone(),
            self.config.mono_font.clone(),
        ];
        for name in candidates {
            if let Some(folder) = preset_folder_key(&name)
                && self.loaded_font_keys.insert(folder.to_string())
            {
                for bytes in load_preset_font_bytes(&name) {
                    tasks.push(font::load(bytes).map(Message::FontLoaded));
                }
            }
        }
        if include_user_dir && self.loaded_font_keys.insert("__user_fonts__".to_string()) {
            for bytes in load_user_custom_font_bytes() {
                tasks.push(font::load(bytes).map(Message::FontLoaded));
            }
        }
        Task::batch(tasks)
    }

    fn make_asset_key(&self, kind: AssetKind, source: &str) -> RenderAssetKey {
        RenderAssetKey {
            kind,
            content_hash: content_hash(source.as_bytes()),
            theme_variant: self.theme,
            scale_x100: 150,
            max_width_px: self.config.readable_width.max_width_px().unwrap_or(960),
        }
    }

    fn queue_rich_assets(&mut self) {
        let blocks = self.tab().doc.blocks.clone();
        self.queue_blocks(&blocks);
    }

    fn queue_blocks(&mut self, blocks: &[BlockNode]) {
        for block in blocks {
            match &block.kind {
                BlockKind::MermaidBlock { source } => {
                    self.submit_asset(
                        AssetKind::Mermaid,
                        source,
                        RenderRequest::Mermaid {
                            source: source.clone(),
                        },
                    );
                }
                BlockKind::MathBlock { latex } => {
                    self.submit_asset(
                        AssetKind::MathBlock,
                        latex,
                        RenderRequest::Math {
                            latex: latex.clone(),
                            display: true,
                            font_size_pt: 16,
                        },
                    );
                }
                BlockKind::Alert { blocks: inner, .. } | BlockKind::BlockQuote(inner) => {
                    self.queue_blocks(inner);
                }
                BlockKind::Carousel { slides } => {
                    for slide in slides {
                        self.queue_blocks(&slide.blocks);
                    }
                }
                BlockKind::List { items, .. } => {
                    for item in items {
                        self.queue_blocks(&item.blocks);
                    }
                }
                BlockKind::Paragraph(inlines) | BlockKind::Heading { inlines, .. } => {
                    self.queue_inline_assets(inlines);
                }
                _ => {}
            }
        }
    }

    fn queue_inline_assets(&mut self, inlines: &[InlineNode]) {
        for inline in inlines {
            match inline {
                InlineNode::MathInline(latex) => {
                    self.submit_asset(
                        AssetKind::MathInline,
                        latex,
                        RenderRequest::Math {
                            latex: latex.clone(),
                            display: false,
                            font_size_pt: 14,
                        },
                    );
                }
                InlineNode::Image { url, .. } => {
                    let resolved = self.resolve_relative_path(url);
                    if let Ok(bytes) = std::fs::read(&resolved) {
                        let is_svg = resolved
                            .extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
                        self.submit_asset(
                            AssetKind::LocalImage,
                            url,
                            RenderRequest::ImageBytes {
                                bytes,
                                is_svg,
                                full_resolution: false,
                            },
                        );
                    }
                }
                InlineNode::Strong(c)
                | InlineNode::Emphasis(c)
                | InlineNode::Strikethrough(c)
                | InlineNode::Link { children: c, .. } => {
                    self.queue_inline_assets(c);
                }
                _ => {}
            }
        }
    }

    fn step_carousel(&mut self, block_id: u64, delta: isize, total: usize) -> Task<Message> {
        if total > 0 {
            let cur = self
                .tab()
                .carousel_index
                .get(&block_id)
                .copied()
                .unwrap_or(0);
            let next = if delta < 0 {
                (cur + total - 1) % total
            } else {
                (cur + 1) % total
            };
            self.tab_mut().carousel_index.insert(block_id, next);
        }
        Task::none()
    }

    fn perform_editor_action(&mut self, action: text_editor::Action) -> Task<Message> {
        let is_edit = action.is_edit();
        self.tab_mut().editor_content.perform(action);
        if is_edit {
            let updated = self.tab().editor_content.text();
            self.apply_source_change(&updated);
        }
        Task::none()
    }

    fn submit_asset(&mut self, kind: AssetKind, source: &str, request: RenderRequest) {
        let key = self.make_asset_key(kind, source);
        if self.assets.contains_key(&key) {
            return;
        }
        self.assets.insert(key, CachedAsset::Pending);
        let _ = self.pool.submit(key, request);
    }

    fn poll_background(&mut self) {
        while let Some(ev) = self.pool.try_recv() {
            let entry = match ev.outcome {
                RenderOutcome::Ready(img) => {
                    if let Some(handle) = rgba_to_iced_handle(&img) {
                        CachedAsset::Ready {
                            handle,
                            width: img.width,
                        }
                    } else {
                        CachedAsset::Fallback {
                            reason: "empty raster output".to_string(),
                            raw_source: String::new(),
                        }
                    }
                }
                RenderOutcome::Fallback { reason, raw_source } => {
                    CachedAsset::Fallback { reason, raw_source }
                }
            };
            self.assets.insert(ev.key, entry);
        }

        let external = self
            .tab()
            .watcher
            .as_ref()
            .and_then(DocumentWatcher::try_recv);
        if let Some(ExternalChangeEvent::Modified { content, .. }) = external {
            match decide_reload(self.tab().buffer.is_dirty()) {
                ReloadPolicy::AutoReload => {
                    let toast = self.tr().toast_external_reloaded;
                    self.reload_buffer(&content, toast);
                }
                ReloadPolicy::ConflictBanner => {
                    self.tab_mut().conflict_disk_content = Some(content);
                }
            }
        }
    }

    fn apply_source_change(&mut self, updated: &str) {
        self.tab_mut().apply_source_change(updated);
        self.queue_rich_assets();
        self.refresh_search_matches();
    }

    fn reload_buffer(&mut self, content: &str, toast: &str) {
        self.tab_mut().reload(content);
        self.queue_rich_assets();
        self.refresh_search_matches();
        self.status_toast = Some(toast.to_string());
    }

    fn handle_checkbox_toggle(&mut self, span: Range<usize>) {
        if self
            .tab_mut()
            .buffer
            .toggle_checkbox_surgical(span)
            .is_err()
        {
            return;
        }
        let updated = self.tab().buffer.text();
        self.tab_mut().editor_content = text_editor::Content::with_text(&updated);
        self.tab_mut().doc = parse_document(&updated);
        self.save_active_tab();
    }

    fn handle_save_document(&mut self) -> Task<Message> {
        if self.tab().file_path.is_none() {
            return self.launch_save_as_dialog();
        }
        self.save_active_tab();
        Task::none()
    }

    fn launch_save_as_dialog(&self) -> Task<Message> {
        let dir = self
            .tab()
            .file_path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| self.workspace_root.clone());
        let suggested = self
            .tab()
            .file_path
            .as_deref()
            .and_then(Path::file_name)
            .map_or_else(
                || "untitled.md".to_string(),
                |name| name.to_string_lossy().into_owned(),
            );
        let t = self.tr();
        Task::perform(
            save_markdown_file(
                dir,
                suggested,
                t.dialog_save_markdown,
                t.dialog_markdown_filter,
            ),
            Message::SaveAsDialogPicked,
        )
    }

    fn save_active_tab_as(&mut self, path: &Path) {
        let clean = normalize_display_path(path);
        match self.tab_mut().save_as(clean.clone()) {
            Ok(_) => {
                self.config.record_recent_file(clean.clone());
                self.save_config_if_enabled();
                self.status_toast = Some(self.locale.toast_saved(&clean.display().to_string()));
            }
            Err(msg) => self.status_toast = Some(msg),
        }
    }

    fn save_active_tab(&mut self) {
        match self.tab_mut().save_to_disk() {
            Ok(_) => self.status_toast = Some(self.tr().toast_saved_plain.to_string()),
            Err(msg) => self.status_toast = Some(msg),
        }
    }

    fn refresh_search_matches(&mut self) {
        let active = matches!(self.top_bar, ActiveTopBar::Search { .. });
        let query = self.search_query.clone();
        self.tab_mut().refresh_search_matches(active, &query);
    }

    fn handle_shortcut(&mut self, key: &Key, modifiers: Modifiers) -> Task<Message> {
        if modifiers.control()
            && let Key::Character(c) = key
        {
            match c.as_str() {
                "e" | "E" => {
                    self.mode = match self.mode {
                        AppMode::Reader => AppMode::Split,
                        AppMode::Split | AppMode::Live | AppMode::ImeSpike | AppMode::Welcome => {
                            AppMode::Reader
                        }
                    };
                }
                "n" | "N" => return self.update(Message::NewTab),
                "o" | "O" if modifiers.shift() => return self.update(Message::OpenFolderDialog),
                "o" | "O" => return self.update(Message::OpenFileDialog),
                "p" | "P" => return self.update(Message::OpenQuickOpen),
                "s" | "S" if modifiers.shift() => return self.update(Message::SaveDocumentAs),
                "s" | "S" => return self.handle_save_document(),
                "f" | "F" => return self.update(Message::ToggleSearch),
                "h" | "H" => return self.update(Message::ToggleReplace),
                "b" | "B" => return self.update(Message::ToggleSidebar),
                "t" | "T" if modifiers.shift() => return self.update(Message::ReopenClosedTab),
                "l" | "L" if modifiers.shift() => self.show_toc = !self.show_toc,
                "," => return self.update(Message::OpenSettings),
                _ => {}
            }
        } else if matches!(key, Key::Named(Named::Escape)) {
            if self.popup != PopupOverlay::None {
                self.popup = PopupOverlay::None;
            } else if !matches!(self.modal, ModalOverlay::None) {
                self.modal = ModalOverlay::None;
            } else if matches!(self.top_bar, ActiveTopBar::Search { .. }) {
                self.top_bar = ActiveTopBar::None;
                self.tab_mut().search_matches.clear();
            } else if self.tab().editing_block.is_some() {
                self.tab_mut().cancel_block_edit();
            }
        }
        Task::none()
    }
}

struct StartupState {
    workspace_root: Option<PathBuf>,
    initial_tab: DocumentTab,
    mode: AppMode,
    show_sidebar: bool,
}

fn resolve_startup_state(target: Option<PathBuf>, config: &AppConfig) -> StartupState {
    match target {
        Some(path) if path.is_dir() => {
            let clean = normalize_display_path(&path);
            let first = scan_workspace_markdown(&clean)
                .ok()
                .and_then(|list| list.into_iter().find(|e| !e.is_dir).map(|e| e.path));
            let (initial_tab, mode) = first
                .and_then(|p| DocumentTab::from_path(p).ok())
                .map_or_else(
                    || {
                        (
                            DocumentTab::from_text(None, "# Penna\n\n", None),
                            AppMode::Welcome,
                        )
                    },
                    |tab| (tab, AppMode::Reader),
                );
            StartupState {
                workspace_root: Some(clean),
                initial_tab,
                mode,
                show_sidebar: true,
            }
        }
        Some(path) => {
            let clean = normalize_display_path(&path);
            let root = infer_workspace_root(&clean);
            let (initial_tab, mode) = DocumentTab::from_path(clean).map_or_else(
                |_| {
                    (
                        DocumentTab::from_text(None, "# Penna\n\n", None),
                        AppMode::Welcome,
                    )
                },
                |tab| (tab, AppMode::Reader),
            );
            StartupState {
                workspace_root: root,
                initial_tab,
                mode,
                show_sidebar: false,
            }
        }
        None => {
            if let Some(ws) = config
                .last_workspace
                .as_deref()
                .filter(|dir| dir.is_dir())
                .map(normalize_display_path)
            {
                let recent_in_ws = config
                    .recent_files
                    .iter()
                    .find(|p| p.starts_with(&ws) && p.is_file())
                    .cloned();
                let candidate = recent_in_ws.or_else(|| {
                    scan_workspace_markdown(&ws)
                        .ok()
                        .and_then(|list| list.into_iter().find(|e| !e.is_dir).map(|e| e.path))
                });
                let (initial_tab, mode) = candidate
                    .and_then(|p| DocumentTab::from_path(p).ok())
                    .map_or_else(
                        || {
                            (
                                DocumentTab::from_text(None, "# Penna\n\n", None),
                                AppMode::Welcome,
                            )
                        },
                        |tab| (tab, AppMode::Reader),
                    );
                return StartupState {
                    workspace_root: Some(ws),
                    initial_tab,
                    mode,
                    show_sidebar: true,
                };
            }
            StartupState {
                workspace_root: None,
                initial_tab: DocumentTab::from_text(None, "# Penna\n\n", None),
                mode: AppMode::Welcome,
                show_sidebar: false,
            }
        }
    }
}

fn infer_workspace_root(file_path: &Path) -> Option<PathBuf> {
    if let Ok(cwd) = std::env::current_dir()
        && cwd.join("README.md").exists()
        && cwd.join("docs").is_dir()
        && let Ok(abs_file) = std::fs::canonicalize(file_path)
        && let Ok(abs_cwd) = std::fs::canonicalize(&cwd)
        && abs_file.starts_with(&abs_cwd)
    {
        return Some(cwd);
    }
    file_path.parent().map(Path::to_path_buf)
}

fn normalize_display_path(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path.to_path_buf()
    }
}

async fn pick_markdown_file(
    initial_dir: Option<PathBuf>,
    title: &'static str,
    filter_label: &'static str,
) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title(title)
        .add_filter(filter_label, &["md", "markdown"]);
    if let Some(dir) = initial_dir.filter(|d| d.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog
        .pick_file()
        .await
        .map(|handle| handle.path().to_path_buf())
}

async fn pick_workspace_folder(
    initial_dir: Option<PathBuf>,
    title: &'static str,
) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new().set_title(title);
    if let Some(dir) = initial_dir.filter(|d| d.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog
        .pick_folder()
        .await
        .map(|handle| handle.path().to_path_buf())
}

async fn save_markdown_file(
    initial_dir: Option<PathBuf>,
    suggested_name: String,
    title: &'static str,
    filter_label: &'static str,
) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title(title)
        .add_filter(filter_label, &["md", "markdown"])
        .set_file_name(suggested_name);
    if let Some(dir) = initial_dir.filter(|d| d.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog
        .save_file()
        .await
        .map(|handle| handle.path().to_path_buf())
}

async fn save_export_file(
    initial_dir: Option<PathBuf>,
    suggested_name: String,
    filter_label: &'static str,
    ext: &str,
) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title(filter_label)
        .add_filter(filter_label, &[ext])
        .set_file_name(suggested_name);
    if let Some(dir) = initial_dir.filter(|d| d.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog
        .save_file()
        .await
        .map(|handle| handle.path().to_path_buf())
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn clamp_dimension(val: f32, min: u32, max: u32) -> u32 {
    if !val.is_finite() {
        return min;
    }
    (val.round() as i64).clamp(i64::from(min), i64::from(max)) as u32
}

fn resolve_initial_theme(setting: ThemeSetting) -> ThemeMode {
    match setting {
        ThemeSetting::Light => ThemeMode::Light,
        ThemeSetting::Dark => ThemeMode::Dark,
        ThemeSetting::System => detect_system_theme(),
    }
}

#[cfg(windows)]
fn detect_system_theme() -> ThemeMode {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("reg.exe")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    if let Ok(output) = out
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.contains("0x0") {
            return ThemeMode::Dark;
        }
    }
    ThemeMode::Light
}

#[cfg(not(windows))]
fn detect_system_theme() -> ThemeMode {
    ThemeMode::Light
}
