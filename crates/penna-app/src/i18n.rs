use penna_fs::{LanguageSetting, ReadableWidth, TabScrollbarMode, TitlebarStyle};

/// Supported desktop UI locales (`en`, `ko`, `ja`, `zh-CN`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Locale {
    /// English (default fallback).
    En,
    /// Korean (`ko`).
    Ko,
    /// Japanese (`ja`).
    Ja,
    /// Simplified Chinese (`zh-CN`).
    ZhCn,
}

/// Parses a BCP-47 or POSIX locale tag (e.g. `ko-KR`, `ja_JP`, `zh-Hans-CN`) into a supported [`Locale`].
pub(crate) fn parse_locale_tag(tag: &str) -> Locale {
    let normalized = tag.trim().to_ascii_lowercase().replace('_', "-");
    let primary = normalized.split('-').next().unwrap_or("");
    match primary {
        "ko" => Locale::Ko,
        "ja" => Locale::Ja,
        "zh" => Locale::ZhCn,
        _ => Locale::En,
    }
}

/// Detects the current OS system locale via `sys-locale`, falling back to [`Locale::En`].
pub(crate) fn detect_system_locale() -> Locale {
    sys_locale::get_locale()
        .as_deref()
        .map_or(Locale::En, parse_locale_tag)
}

/// Resolves a persisted [`LanguageSetting`] into the active runtime [`Locale`].
pub(crate) fn resolve_locale(setting: LanguageSetting) -> Locale {
    match setting {
        LanguageSetting::System => detect_system_locale(),
        LanguageSetting::En => Locale::En,
        LanguageSetting::Ko => Locale::Ko,
        LanguageSetting::Ja => Locale::Ja,
        LanguageSetting::ZhCn => Locale::ZhCn,
    }
}

/// Static UI translation catalog for all supported locales.
#[derive(Debug, Clone, Copy)]
pub(crate) struct UiStrings {
    pub window_title_start: &'static str,
    pub start_title: &'static str,
    pub top_files: &'static str,
    pub top_reader: &'static str,
    pub top_split: &'static str,
    pub top_live: &'static str,
    pub top_toc: &'static str,
    pub top_settings: &'static str,

    pub conflict_banner_text: &'static str,
    pub conflict_reload: &'static str,
    pub conflict_keep: &'static str,

    pub snippet_todo: &'static str,
    pub snippet_alert: &'static str,
    pub snippet_code: &'static str,
    pub snippet_math: &'static str,
    pub snippet_table: &'static str,
    pub snippet_carousel: &'static str,

    pub status_modified: &'static str,
    pub status_clean: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub theme_system: &'static str,
    pub width_narrow: &'static str,
    pub width_medium: &'static str,
    pub width_wide: &'static str,
    pub width_full: &'static str,

    pub no_workspace_heading: &'static str,
    pub sidebar_folder: &'static str,
    pub sidebar_home: &'static str,
    pub sidebar_no_workspace_hint: &'static str,
    pub sidebar_open_folder: &'static str,
    pub recent_workspaces: &'static str,
    pub sidebar_empty_folder: &'static str,
    pub sidebar_new_note: &'static str,

    pub welcome_subtitle: &'static str,
    pub welcome_open_workspace: &'static str,
    pub welcome_open_file: &'static str,
    pub welcome_new_document: &'static str,
    pub recent_files: &'static str,
    pub no_recent_workspaces: &'static str,
    pub no_recent_files: &'static str,
    pub welcome_tip: &'static str,

    pub find_label: &'static str,
    pub search_placeholder: &'static str,
    pub replace_btn: &'static str,
    pub close_btn: &'static str,
    pub replace_label: &'static str,
    pub replace_placeholder: &'static str,
    pub replace_all_btn: &'static str,

    pub menu_new_document: &'static str,
    pub menu_open_file: &'static str,
    pub menu_open_workspace: &'static str,
    pub menu_save: &'static str,
    pub menu_save_as: &'static str,
    pub menu_export_html: &'static str,
    pub menu_export_pdf: &'static str,
    pub menu_quick_open: &'static str,
    pub menu_welcome: &'static str,
    pub menu_toggle_files: &'static str,
    pub menu_toggle_toc: &'static str,
    pub menu_find_replace: &'static str,
    pub menu_settings: &'static str,
    pub menu_quit: &'static str,

    pub readable_width_header: &'static str,

    pub settings_title: &'static str,
    pub close_esc: &'static str,
    pub nav_appearance: &'static str,
    pub nav_typography: &'static str,
    pub nav_editor: &'static str,
    pub nav_workspace: &'static str,

    pub heading_language: &'static str,
    pub lang_system: &'static str,
    pub heading_titlebar: &'static str,
    pub titlebar_compact: &'static str,
    pub titlebar_native: &'static str,
    pub heading_color_theme: &'static str,
    pub heading_tab_scrollbar: &'static str,
    pub tab_scroll_hidden: &'static str,
    pub tab_scroll_thin: &'static str,

    pub heading_prose_font: &'static str,
    pub font_system: &'static str,
    pub custom_prose_placeholder: &'static str,
    pub apply_btn: &'static str,
    pub heading_mono_font: &'static str,
    pub custom_mono_placeholder: &'static str,
    pub heading_font_size_line: &'static str,
    pub custom_font_hint: &'static str,

    pub heading_readable_width: &'static str,
    pub width_narrow_detail: &'static str,
    pub width_medium_detail: &'static str,
    pub width_wide_detail: &'static str,
    pub width_full_detail: &'static str,
    pub heading_code_blocks: &'static str,
    pub line_numbers_on: &'static str,
    pub line_numbers_off: &'static str,

    pub heading_assets_dir: &'static str,
    pub heading_history: &'static str,
    pub clear_recent_history: &'static str,

    pub quick_open_title: &'static str,
    pub quick_open_placeholder: &'static str,
    pub esc_label: &'static str,

    pub unsaved_title: &'static str,
    pub cancel_btn: &'static str,
    pub dont_save_btn: &'static str,
    pub save_btn: &'static str,

    pub outline_header: &'static str,
    pub edit_btn: &'static str,
    pub live_edit_badge: &'static str,
    pub table_add_row: &'static str,
    pub table_add_col: &'static str,
    pub table_format: &'static str,
    pub done_btn: &'static str,
    pub copied_btn: &'static str,
    pub copy_btn: &'static str,
    pub previous_btn: &'static str,
    pub next_btn: &'static str,
    pub empty_carousel: &'static str,
    pub asset_mermaid: &'static str,
    pub asset_math: &'static str,

    pub dialog_open_markdown: &'static str,
    pub dialog_open_workspace: &'static str,
    pub dialog_save_markdown: &'static str,
    pub dialog_markdown_filter: &'static str,
    pub dialog_html_filter: &'static str,
    pub dialog_pdf_filter: &'static str,

    pub toast_copied_code: &'static str,
    pub toast_reloaded: &'static str,
    pub toast_kept_local: &'static str,
    pub toast_external_reloaded: &'static str,
    pub toast_added_row: &'static str,
    pub toast_added_col: &'static str,
    pub toast_formatted_table: &'static str,
    pub toast_cleared_history: &'static str,
    pub toast_no_workspace: &'static str,
    pub toast_refreshed: &'static str,
    pub toast_save_before_drop: &'static str,
    pub toast_read_image_failed: &'static str,
    pub toast_saved_plain: &'static str,
}

const EN: UiStrings = UiStrings {
    window_title_start: "Penna — Start",
    start_title: "Start",
    top_files: "Files",
    top_reader: "Reader",
    top_split: "Split",
    top_live: "Live",
    top_toc: "TOC",
    top_settings: "Settings",

    conflict_banner_text: "External file change detected while local edits exist.",
    conflict_reload: "Reload from Disk",
    conflict_keep: "Keep My Edits",

    snippet_todo: "Todo",
    snippet_alert: "Alert",
    snippet_code: "Code",
    snippet_math: "Math",
    snippet_table: "Table",
    snippet_carousel: "Carousel",

    status_modified: "Modified",
    status_clean: "Clean",
    theme_light: "Light",
    theme_dark: "Dark",
    theme_system: "System",
    width_narrow: "Narrow",
    width_medium: "Medium",
    width_wide: "Wide",
    width_full: "Full",

    no_workspace_heading: "NO WORKSPACE",
    sidebar_folder: "Folder",
    sidebar_home: "Home",
    sidebar_no_workspace_hint: "Open a folder to browse Markdown files.",
    sidebar_open_folder: "Open Folder...",
    recent_workspaces: "RECENT WORKSPACES",
    sidebar_empty_folder: "No .md files in this folder.",
    sidebar_new_note: "New Note",

    welcome_subtitle: "Pure-Rust Native Markdown Viewer & Editor",
    welcome_open_workspace: "Open Workspace",
    welcome_open_file: "Open File",
    welcome_new_document: "New Document",
    recent_files: "RECENT FILES",
    no_recent_workspaces: "No recent workspaces yet.",
    no_recent_files: "No recent files yet.",
    welcome_tip: "Tip: Drag & drop any folder or .md file into this window to open it.",

    find_label: "Find:",
    search_placeholder: "Search document...",
    replace_btn: "Replace",
    close_btn: "Close",
    replace_label: "Replace:",
    replace_placeholder: "Replace with...",
    replace_all_btn: "Replace All",

    menu_new_document: "New Document",
    menu_open_file: "Open File...",
    menu_open_workspace: "Open Workspace...",
    menu_save: "Save",
    menu_save_as: "Save As...",
    menu_export_html: "Export HTML...",
    menu_export_pdf: "Export PDF...",
    menu_quick_open: "Quick Open...",
    menu_welcome: "Start / Welcome",
    menu_toggle_files: "Toggle Files Sidebar",
    menu_toggle_toc: "Toggle Outline TOC",
    menu_find_replace: "Find & Replace",
    menu_settings: "Settings...",
    menu_quit: "Quit",

    readable_width_header: "READABLE WIDTH",

    settings_title: "Settings",
    close_esc: "Close (Esc)",
    nav_appearance: "Appearance",
    nav_typography: "Typography",
    nav_editor: "Editor & Layout",
    nav_workspace: "Workspace",

    heading_language: "Language",
    lang_system: "System (Auto)",
    heading_titlebar: "Titlebar Style",
    titlebar_compact: "Compact (Default)",
    titlebar_native: "Native OS",
    heading_color_theme: "Color Theme",
    heading_tab_scrollbar: "Tab Bar Scrollbar",
    tab_scroll_hidden: "Hidden (Wheel Scroll, Default)",
    tab_scroll_thin: "Thin (3px)",

    heading_prose_font: "Prose Font",
    font_system: "System",
    custom_prose_placeholder: "Custom prose font...",
    apply_btn: "Apply",
    heading_mono_font: "Code Monospace Font",
    custom_mono_placeholder: "Custom mono font...",
    heading_font_size_line: "Font Size & Line Height",
    custom_font_hint: "Custom .ttf/.otf fonts in %APPDATA%\\Penna\\fonts\\ are loaded automatically.",

    heading_readable_width: "Readable Document Width",
    width_narrow_detail: "Narrow (640px)",
    width_medium_detail: "Medium (780px)",
    width_wide_detail: "Wide (960px)",
    width_full_detail: "Full (100%)",
    heading_code_blocks: "Code Blocks",
    line_numbers_on: "Line Numbers: On",
    line_numbers_off: "Line Numbers: Off",

    heading_assets_dir: "Dropped Image Assets Folder",
    heading_history: "History",
    clear_recent_history: "Clear Recent Workspaces & Files",

    quick_open_title: "Quick Open (Ctrl+P)",
    quick_open_placeholder: "Type filename to open...",
    esc_label: "Esc",

    unsaved_title: "Unsaved Changes",
    cancel_btn: "Cancel",
    dont_save_btn: "Don't Save",
    save_btn: "Save",

    outline_header: "OUTLINE",
    edit_btn: "Edit",
    live_edit_badge: "LIVE EDIT",
    table_add_row: "+ Row",
    table_add_col: "+ Col",
    table_format: "Format",
    done_btn: "Done",
    copied_btn: "Copied",
    copy_btn: "Copy",
    previous_btn: "Previous",
    next_btn: "Next",
    empty_carousel: "(empty carousel)",
    asset_mermaid: "Mermaid diagram",
    asset_math: "LaTeX math",

    dialog_open_markdown: "Open Markdown File",
    dialog_open_workspace: "Open Workspace Folder",
    dialog_save_markdown: "Save Markdown File",
    dialog_markdown_filter: "Markdown",
    dialog_html_filter: "HTML Document",
    dialog_pdf_filter: "PDF Document",

    toast_copied_code: "Copied code block",
    toast_reloaded: "Reloaded from disk",
    toast_kept_local: "Kept local edits",
    toast_external_reloaded: "External change reloaded",
    toast_added_row: "Added table row",
    toast_added_col: "Added table column",
    toast_formatted_table: "Formatted table",
    toast_cleared_history: "Cleared recent history",
    toast_no_workspace: "No workspace folder selected",
    toast_refreshed: "Refreshed workspace",
    toast_save_before_drop: "Save document first before dropping images",
    toast_read_image_failed: "Failed to read dropped image",
    toast_saved_plain: "Saved",
};

const KO: UiStrings = UiStrings {
    window_title_start: "Penna — 시작",
    start_title: "시작",
    top_files: "파일",
    top_reader: "읽기",
    top_split: "분할",
    top_live: "라이브",
    top_toc: "목차",
    top_settings: "설정",

    conflict_banner_text: "로컬 편집 내용이 있는 상태에서 외부 파일이 변경되었습니다.",
    conflict_reload: "디스크에서 다시 불러오기",
    conflict_keep: "내 편집 유지",

    snippet_todo: "할 일",
    snippet_alert: "알림",
    snippet_code: "코드",
    snippet_math: "수식",
    snippet_table: "표",
    snippet_carousel: "캐러셀",

    status_modified: "수정됨",
    status_clean: "저장됨",
    theme_light: "라이트",
    theme_dark: "다크",
    theme_system: "시스템",
    width_narrow: "좁게",
    width_medium: "보통",
    width_wide: "넓게",
    width_full: "전체",

    no_workspace_heading: "워크스페이스 없음",
    sidebar_folder: "폴더",
    sidebar_home: "홈",
    sidebar_no_workspace_hint: "Markdown 파일을 탐색할 폴더를 여세요.",
    sidebar_open_folder: "폴더 열기...",
    recent_workspaces: "최근 워크스페이스",
    sidebar_empty_folder: "이 폴더에 .md 파일이 없습니다.",
    sidebar_new_note: "새 노트",

    welcome_subtitle: "순수 Rust 네이티브 마크다운 뷰어 & 에디터",
    welcome_open_workspace: "워크스페이스 열기",
    welcome_open_file: "파일 열기",
    welcome_new_document: "새 문서",
    recent_files: "최근 파일",
    no_recent_workspaces: "최근 워크스페이스가 없습니다.",
    no_recent_files: "최근 파일이 없습니다.",
    welcome_tip: "팁: 폴더나 .md 파일을 이 창으로 드래그 앤 드롭해 바로 열 수 있습니다.",

    find_label: "찾기:",
    search_placeholder: "문서 내 검색...",
    replace_btn: "바꾸기",
    close_btn: "닫기",
    replace_label: "바꾸기:",
    replace_placeholder: "바꿀 내용...",
    replace_all_btn: "모두 바꾸기",

    menu_new_document: "새 문서",
    menu_open_file: "파일 열기...",
    menu_open_workspace: "워크스페이스 열기...",
    menu_save: "저장",
    menu_save_as: "다른 이름으로 저장...",
    menu_export_html: "HTML 내보내기...",
    menu_export_pdf: "PDF 내보내기...",
    menu_quick_open: "빠른 열기...",
    menu_welcome: "시작 화면",
    menu_toggle_files: "파일 사이드바 전환",
    menu_toggle_toc: "목차(TOC) 전환",
    menu_find_replace: "찾기 및 바꾸기",
    menu_settings: "설정...",
    menu_quit: "종료",

    readable_width_header: "본문 읽기 너비",

    settings_title: "설정",
    close_esc: "닫기 (Esc)",
    nav_appearance: "모양",
    nav_typography: "타이포그래피",
    nav_editor: "편집기 및 레이아웃",
    nav_workspace: "워크스페이스",

    heading_language: "언어",
    lang_system: "시스템 (자동)",
    heading_titlebar: "타이틀바 스타일",
    titlebar_compact: "Compact (기본값)",
    titlebar_native: "기본 OS 타이틀바",
    heading_color_theme: "색상 테마",
    heading_tab_scrollbar: "탭 바 스크롤바",
    tab_scroll_hidden: "숨김 (휠 스크롤, 기본값)",
    tab_scroll_thin: "얇은 바 (3px)",

    heading_prose_font: "본문 폰트",
    font_system: "시스템",
    custom_prose_placeholder: "사용자 본문 폰트...",
    apply_btn: "적용",
    heading_mono_font: "코드 고정폭 폰트",
    custom_mono_placeholder: "사용자 고정폭 폰트...",
    heading_font_size_line: "글꼴 크기 및 줄 간격",
    custom_font_hint: "%APPDATA%\\Penna\\fonts\\ 폴더의 .ttf/.otf 폰트는 자동으로 로드됩니다.",

    heading_readable_width: "본문 최대 너비",
    width_narrow_detail: "좁게 (640px)",
    width_medium_detail: "보통 (780px)",
    width_wide_detail: "넓게 (960px)",
    width_full_detail: "전체 (100%)",
    heading_code_blocks: "코드 블록",
    line_numbers_on: "줄 번호: 켜짐",
    line_numbers_off: "줄 번호: 꺼짐",

    heading_assets_dir: "드롭된 이미지 저장 폴더",
    heading_history: "기록",
    clear_recent_history: "최근 워크스페이스 및 파일 기록 지우기",

    quick_open_title: "빠른 열기 (Ctrl+P)",
    quick_open_placeholder: "열 파일 이름을 입력하세요...",
    esc_label: "Esc",

    unsaved_title: "저장되지 않은 변경 사항",
    cancel_btn: "취소",
    dont_save_btn: "저장 안 함",
    save_btn: "저장",

    outline_header: "목차",
    edit_btn: "편집",
    live_edit_badge: "라이브 편집",
    table_add_row: "+ 행",
    table_add_col: "+ 열",
    table_format: "정렬",
    done_btn: "완료",
    copied_btn: "복사됨",
    copy_btn: "복사",
    previous_btn: "이전",
    next_btn: "다음",
    empty_carousel: "(빈 캐러셀)",
    asset_mermaid: "Mermaid 다이어그램",
    asset_math: "LaTeX 수식",

    dialog_open_markdown: "마크다운 파일 열기",
    dialog_open_workspace: "워크스페이스 폴더 열기",
    dialog_save_markdown: "마크다운 파일 저장",
    dialog_markdown_filter: "Markdown",
    dialog_html_filter: "HTML 문서",
    dialog_pdf_filter: "PDF 문서",

    toast_copied_code: "코드 블록 복사됨",
    toast_reloaded: "디스크에서 다시 불러옴",
    toast_kept_local: "로컬 편집 유지됨",
    toast_external_reloaded: "외부 변경 사항 반영됨",
    toast_added_row: "표 행 추가됨",
    toast_added_col: "표 열 추가됨",
    toast_formatted_table: "표 서식 정렬됨",
    toast_cleared_history: "최근 기록을 지웠습니다",
    toast_no_workspace: "선택된 워크스페이스 폴더가 없습니다",
    toast_refreshed: "워크스페이스 새로고침 완료",
    toast_save_before_drop: "이미지를 드롭하기 전에 먼저 문서를 저장해 주세요",
    toast_read_image_failed: "드롭된 이미지를 읽지 못했습니다",
    toast_saved_plain: "저장됨",
};

const JA: UiStrings = UiStrings {
    window_title_start: "Penna — スタート",
    start_title: "スタート",
    top_files: "ファイル",
    top_reader: "リーダー",
    top_split: "分割",
    top_live: "ライブ",
    top_toc: "目次",
    top_settings: "設定",

    conflict_banner_text: "ローカル編集がある状態で外部ファイルが変更されました。",
    conflict_reload: "ディスクから再読み込み",
    conflict_keep: "編集を維持",

    snippet_todo: "タスク",
    snippet_alert: "アラート",
    snippet_code: "コード",
    snippet_math: "数式",
    snippet_table: "表",
    snippet_carousel: "カルーセル",

    status_modified: "未保存",
    status_clean: "保存済み",
    theme_light: "ライト",
    theme_dark: "ダーク",
    theme_system: "システム",
    width_narrow: "狭め",
    width_medium: "標準",
    width_wide: "広め",
    width_full: "全幅",

    no_workspace_heading: "ワークスペースなし",
    sidebar_folder: "フォルダ",
    sidebar_home: "ホーム",
    sidebar_no_workspace_hint: "Markdownファイルを開くフォルダを選択してください。",
    sidebar_open_folder: "フォルダを開く...",
    recent_workspaces: "最近のワークスペース",
    sidebar_empty_folder: "このフォルダに .md ファイルがありません。",
    sidebar_new_note: "新規ノート",

    welcome_subtitle: "純粋 Rust ネイティブ Markdown ビューア＆エディタ",
    welcome_open_workspace: "ワークスペースを開く",
    welcome_open_file: "ファイルを開く",
    welcome_new_document: "新規ドキュメント",
    recent_files: "最近のファイル",
    no_recent_workspaces: "最近のワークスペースはまだありません。",
    no_recent_files: "最近のファイルはまだありません。",
    welcome_tip: "ヒント: フォルダや .md ファイルをこのウィンドウにドラッグ＆ドロップして開けます。",

    find_label: "検索:",
    search_placeholder: "ドキュメント内を検索...",
    replace_btn: "置換",
    close_btn: "閉じる",
    replace_label: "置換:",
    replace_placeholder: "置換後の文字列...",
    replace_all_btn: "すべて置換",

    menu_new_document: "新規ドキュメント",
    menu_open_file: "ファイルを開く...",
    menu_open_workspace: "ワークスペースを開く...",
    menu_save: "保存",
    menu_save_as: "名前を付けて保存...",
    menu_export_html: "HTML エクスポート...",
    menu_export_pdf: "PDF エクスポート...",
    menu_quick_open: "クイックオープン...",
    menu_welcome: "スタート画面",
    menu_toggle_files: "ファイルサイドバー切替",
    menu_toggle_toc: "目次(TOC)切替",
    menu_find_replace: "検索と置換",
    menu_settings: "設定...",
    menu_quit: "終了",

    readable_width_header: "本文表示幅",

    settings_title: "設定",
    close_esc: "閉じる (Esc)",
    nav_appearance: "外観",
    nav_typography: "タイポグラフィ",
    nav_editor: "エディタとレイアウト",
    nav_workspace: "ワークスペース",

    heading_language: "言語",
    lang_system: "システム (自動)",
    heading_titlebar: "タイトルバースタイル",
    titlebar_compact: "Compact (既定)",
    titlebar_native: "OS 標準タイトルバー",
    heading_color_theme: "カラーテーマ",
    heading_tab_scrollbar: "タブバースクロールバー",
    tab_scroll_hidden: "非表示 (ホイールスクロール, 既定)",
    tab_scroll_thin: "細線 (3px)",

    heading_prose_font: "本文フォント",
    font_system: "システム",
    custom_prose_placeholder: "カスタム本文フォント...",
    apply_btn: "適用",
    heading_mono_font: "等幅コードフォント",
    custom_mono_placeholder: "カスタム等幅フォント...",
    heading_font_size_line: "フォントサイズと行間",
    custom_font_hint: "%APPDATA%\\Penna\\fonts\\ の .ttf/.otf フォントは自動的に読み込まれます。",

    heading_readable_width: "本文の最大幅",
    width_narrow_detail: "狭め (640px)",
    width_medium_detail: "標準 (780px)",
    width_wide_detail: "広め (960px)",
    width_full_detail: "全幅 (100%)",
    heading_code_blocks: "コードブロック",
    line_numbers_on: "行番号: オン",
    line_numbers_off: "行番号: オフ",

    heading_assets_dir: "ドロップ画像の保存フォルダ",
    heading_history: "履歴",
    clear_recent_history: "最近のワークスペースとファイル履歴を消去",

    quick_open_title: "クイックオープン (Ctrl+P)",
    quick_open_placeholder: "ファイル名を入力して開く...",
    esc_label: "Esc",

    unsaved_title: "未保存の変更",
    cancel_btn: "キャンセル",
    dont_save_btn: "保存しない",
    save_btn: "保存",

    outline_header: "目次",
    edit_btn: "編集",
    live_edit_badge: "ライブ編集",
    table_add_row: "+ 行",
    table_add_col: "+ 列",
    table_format: "整形",
    done_btn: "完了",
    copied_btn: "コピー済み",
    copy_btn: "コピー",
    previous_btn: "前へ",
    next_btn: "次へ",
    empty_carousel: "(空のカルーセル)",
    asset_mermaid: "Mermaid 図",
    asset_math: "LaTeX 数式",

    dialog_open_markdown: "Markdown ファイルを開く",
    dialog_open_workspace: "ワークスペースフォルダを開く",
    dialog_save_markdown: "Markdown ファイルを保存",
    dialog_markdown_filter: "Markdown",
    dialog_html_filter: "HTML ドキュメント",
    dialog_pdf_filter: "PDF ドキュメント",

    toast_copied_code: "コードブロックをコピーしました",
    toast_reloaded: "ディスクから再読み込みしました",
    toast_kept_local: "ローカル編集を維持しました",
    toast_external_reloaded: "外部の変更を再読み込みしました",
    toast_added_row: "行を追加しました",
    toast_added_col: "列を追加しました",
    toast_formatted_table: "表を整形しました",
    toast_cleared_history: "履歴を消去しました",
    toast_no_workspace: "ワークスペースフォルダが未選択です",
    toast_refreshed: "ワークスペースを更新しました",
    toast_save_before_drop: "画像をドロップする前にドキュメントを保存してください",
    toast_read_image_failed: "ドロップ画像の読み込みに失敗しました",
    toast_saved_plain: "保存しました",
};

const ZH_CN: UiStrings = UiStrings {
    window_title_start: "Penna — 开始",
    start_title: "开始",
    top_files: "文件",
    top_reader: "阅读",
    top_split: "分栏",
    top_live: "实时",
    top_toc: "目录",
    top_settings: "设置",

    conflict_banner_text: "检测到外部文件已更改，同时存在未保存的本地编辑。",
    conflict_reload: "从磁盘重新加载",
    conflict_keep: "保留本地编辑",

    snippet_todo: "待办",
    snippet_alert: "提示",
    snippet_code: "代码",
    snippet_math: "公式",
    snippet_table: "表格",
    snippet_carousel: "轮播",

    status_modified: "已修改",
    status_clean: "已保存",
    theme_light: "浅色",
    theme_dark: "深色",
    theme_system: "跟随系统",
    width_narrow: "较窄",
    width_medium: "适中",
    width_wide: "较宽",
    width_full: "全宽",

    no_workspace_heading: "无工作区",
    sidebar_folder: "文件夹",
    sidebar_home: "主页",
    sidebar_no_workspace_hint: "打开文件夹以浏览 Markdown 文件。",
    sidebar_open_folder: "打开文件夹...",
    recent_workspaces: "最近的工作区",
    sidebar_empty_folder: "此文件夹中没有 .md 文件。",
    sidebar_new_note: "新建笔记",

    welcome_subtitle: "纯 Rust 原生 Markdown 阅读器与编辑器",
    welcome_open_workspace: "打开工作区",
    welcome_open_file: "打开文件",
    welcome_new_document: "新建文档",
    recent_files: "最近的文件",
    no_recent_workspaces: "暂无最近工作区。",
    no_recent_files: "暂无最近文件。",
    welcome_tip: "提示：可将任意文件夹或 .md 文件拖放到此窗口直接打开。",

    find_label: "查找:",
    search_placeholder: "搜索文档...",
    replace_btn: "替换",
    close_btn: "关闭",
    replace_label: "替换为:",
    replace_placeholder: "输入替换文本...",
    replace_all_btn: "全部替换",

    menu_new_document: "新建文档",
    menu_open_file: "打开文件...",
    menu_open_workspace: "打开工作区...",
    menu_save: "保存",
    menu_save_as: "另存为...",
    menu_export_html: "导出 HTML...",
    menu_export_pdf: "导出 PDF...",
    menu_quick_open: "快速打开...",
    menu_welcome: "开始页面",
    menu_toggle_files: "切换文件侧栏",
    menu_toggle_toc: "切换目录大纲",
    menu_find_replace: "查找和替换",
    menu_settings: "设置...",
    menu_quit: "退出",

    readable_width_header: "阅读栏宽度",

    settings_title: "设置",
    close_esc: "关闭 (Esc)",
    nav_appearance: "外观",
    nav_typography: "排版字体",
    nav_editor: "编辑器与布局",
    nav_workspace: "工作区",

    heading_language: "界面语言",
    lang_system: "跟随系统 (自动)",
    heading_titlebar: "标题栏样式",
    titlebar_compact: "Compact (默认)",
    titlebar_native: "系统原生标题栏",
    heading_color_theme: "配色主题",
    heading_tab_scrollbar: "标签栏滚动条",
    tab_scroll_hidden: "隐藏 (滚轮滚动, 默认)",
    tab_scroll_thin: "细滚动条 (3px)",

    heading_prose_font: "正文字体",
    font_system: "系统默认",
    custom_prose_placeholder: "自定义正文字体...",
    apply_btn: "应用",
    heading_mono_font: "等宽代码字体",
    custom_mono_placeholder: "自定义等宽字体...",
    heading_font_size_line: "字号与行高",
    custom_font_hint: "放在 %APPDATA%\\Penna\\fonts\\ 中的自定义 .ttf/.otf 字体会自动加载。",

    heading_readable_width: "正文阅读宽度",
    width_narrow_detail: "较窄 (640px)",
    width_medium_detail: "适中 (780px)",
    width_wide_detail: "较宽 (960px)",
    width_full_detail: "全宽 (100%)",
    heading_code_blocks: "代码块",
    line_numbers_on: "行号显示: 开启",
    line_numbers_off: "行号显示: 关闭",

    heading_assets_dir: "拖放图片资源目录",
    heading_history: "历史记录",
    clear_recent_history: "清除最近工作区与文件记录",

    quick_open_title: "快速打开 (Ctrl+P)",
    quick_open_placeholder: "输入文件名以打开...",
    esc_label: "Esc",

    unsaved_title: "未保存的更改",
    cancel_btn: "取消",
    dont_save_btn: "不保存",
    save_btn: "保存",

    outline_header: "目录",
    edit_btn: "编辑",
    live_edit_badge: "实时编辑",
    table_add_row: "+ 行",
    table_add_col: "+ 列",
    table_format: "对齐",
    done_btn: "完成",
    copied_btn: "已复制",
    copy_btn: "复制",
    previous_btn: "上一页",
    next_btn: "下一页",
    empty_carousel: "(空轮播)",
    asset_mermaid: "Mermaid 图表",
    asset_math: "LaTeX 公式",

    dialog_open_markdown: "打开 Markdown 文件",
    dialog_open_workspace: "打开工作区文件夹",
    dialog_save_markdown: "保存 Markdown 文件",
    dialog_markdown_filter: "Markdown",
    dialog_html_filter: "HTML 文档",
    dialog_pdf_filter: "PDF 文档",

    toast_copied_code: "已复制代码块",
    toast_reloaded: "已从磁盘重新加载",
    toast_kept_local: "已保留本地编辑",
    toast_external_reloaded: "已重新加载外部更改",
    toast_added_row: "已添加表格行",
    toast_added_col: "已添加表格列",
    toast_formatted_table: "已格式化表格",
    toast_cleared_history: "已清除最近历史记录",
    toast_no_workspace: "未选择工作区文件夹",
    toast_refreshed: "已刷新工作区",
    toast_save_before_drop: "拖放图片前请先保存文档",
    toast_read_image_failed: "读取拖放的图片失败",
    toast_saved_plain: "已保存",
};

/// Returns the static UI strings table for `locale`.
pub(crate) const fn ui_strings(locale: Locale) -> &'static UiStrings {
    match locale {
        Locale::En => &EN,
        Locale::Ko => &KO,
        Locale::Ja => &JA,
        Locale::ZhCn => &ZH_CN,
    }
}

impl Locale {
    pub(crate) const fn strings(self) -> &'static UiStrings {
        ui_strings(self)
    }

    pub(crate) fn open_tabs_header(self, count: usize) -> String {
        match self {
            Self::En => format!("OPEN TABS ({count})"),
            Self::Ko => format!("열린 탭 ({count})"),
            Self::Ja => format!("開いているタブ ({count})"),
            Self::ZhCn => format!("打开的标签页 ({count})"),
        }
    }

    pub(crate) fn matches_count(self, count: usize) -> String {
        match self {
            Self::En => format!("{count} matches"),
            Self::Ko => format!("{count}개 일치"),
            Self::Ja => format!("{count} 件一致"),
            Self::ZhCn => format!("{count} 项匹配"),
        }
    }

    pub(crate) fn words_count(self, words: usize) -> String {
        match self {
            Self::En => format!("{words} words"),
            Self::Ko => format!("{words}단어"),
            Self::Ja => format!("{words} 語"),
            Self::ZhCn => format!("{words} 词"),
        }
    }

    pub(crate) fn ln_col(self, line: usize, col: usize) -> String {
        match self {
            Self::En => format!("Ln {line}, Col {col}"),
            Self::Ko => format!("{line}행, {col}열"),
            Self::Ja => format!("{line}行, {col}列"),
            Self::ZhCn => format!("第 {line} 行, 第 {col} 列"),
        }
    }

    pub(crate) fn width_name(self, width: ReadableWidth) -> &'static str {
        let s = self.strings();
        match width {
            ReadableWidth::Narrow => s.width_narrow,
            ReadableWidth::Medium => s.width_medium,
            ReadableWidth::Wide => s.width_wide,
            ReadableWidth::Full => s.width_full,
        }
    }

    pub(crate) fn width_badge(self, width: ReadableWidth) -> String {
        let name = self.width_name(width);
        match self {
            Self::En => format!("Width: {name}"),
            Self::Ko => format!("너비: {name}"),
            Self::Ja => format!("幅: {name}"),
            Self::ZhCn => format!("宽度: {name}"),
        }
    }

    pub(crate) fn line_height_value(self, line_height: f32) -> String {
        match self {
            Self::En => format!("Line {line_height:.1}"),
            Self::Ko => format!("줄간격 {line_height:.1}"),
            Self::Ja => format!("行間 {line_height:.1}"),
            Self::ZhCn => format!("行高 {line_height:.1}"),
        }
    }

    pub(crate) fn save_tab_prompt(self, title: &str) -> String {
        let clean = title.trim_end_matches('*');
        match self {
            Self::En => format!("Save changes to \"{clean}\" before closing?"),
            Self::Ko => format!("닫기 전에 \"{clean}\"의 변경 사항을 저장할까요?"),
            Self::Ja => format!("閉じる前に \"{clean}\" への変更を保存しますか？"),
            Self::ZhCn => format!("关闭前是否保存对 \"{clean}\" 的更改？"),
        }
    }

    pub(crate) fn save_window_prompt(self, dirty_count: usize) -> String {
        match self {
            Self::En => {
                if dirty_count == 1 {
                    "You have 1 tab with unsaved changes. Save before exiting?".to_string()
                } else {
                    format!(
                        "You have {dirty_count} tabs with unsaved changes. Save before exiting?"
                    )
                }
            }
            Self::Ko => {
                format!(
                    "저장되지 않은 변경 사항이 있는 탭이 {dirty_count}개 있습니다. 종료 전에 저장할까요?"
                )
            }
            Self::Ja => {
                format!("未保存の変更があるタブが {dirty_count} 件あります。終了前に保存しますか？")
            }
            Self::ZhCn => {
                format!("有 {dirty_count} 个标签页包含未保存的更改。退出前是否保存？")
            }
        }
    }

    pub(crate) fn failed_to_render(self, label: &str, reason: &str) -> String {
        match self {
            Self::En => format!("Failed to render {label}: {reason}"),
            Self::Ko => format!("{label} 렌더링 실패: {reason}"),
            Self::Ja => format!("{label} の描画に失敗しました: {reason}"),
            Self::ZhCn => format!("{label} 渲染失败: {reason}"),
        }
    }

    pub(crate) fn rendering_asset(self, label: &str) -> String {
        match self {
            Self::En => format!("Rendering {label}..."),
            Self::Ko => format!("{label} 렌더링 중..."),
            Self::Ja => format!("{label} を描画中..."),
            Self::ZhCn => format!("正在渲染 {label}..."),
        }
    }

    pub(crate) fn toast_replaced(self, count: usize) -> String {
        match self {
            Self::En => format!("Replaced {count} occurrences"),
            Self::Ko => format!("{count}개 항목을 바꾸었습니다"),
            Self::Ja => format!("{count} 件を置換しました"),
            Self::ZhCn => format!("已替换 {count} 处"),
        }
    }

    pub(crate) fn toast_titlebar(self, style: TitlebarStyle) -> String {
        let s = self.strings();
        let val = match style {
            TitlebarStyle::Compact => s.titlebar_compact,
            TitlebarStyle::Native => s.titlebar_native,
        };
        match self {
            Self::En => format!("Titlebar: {val}"),
            Self::Ko => format!("타이틀바: {val}"),
            Self::Ja => format!("タイトルバー: {val}"),
            Self::ZhCn => format!("标题栏: {val}"),
        }
    }

    pub(crate) fn toast_tab_scrollbar(self, mode: TabScrollbarMode) -> String {
        let s = self.strings();
        let val = match mode {
            TabScrollbarMode::Hidden => s.tab_scroll_hidden,
            TabScrollbarMode::Thin => s.tab_scroll_thin,
        };
        match self {
            Self::En => format!("Tab scrollbar: {val}"),
            Self::Ko => format!("탭 스크롤바: {val}"),
            Self::Ja => format!("タブスクロールバー: {val}"),
            Self::ZhCn => format!("标签栏滚动条: {val}"),
        }
    }

    pub(crate) fn toast_language(self, setting: LanguageSetting) -> String {
        let label = match setting {
            LanguageSetting::System => self.strings().lang_system,
            LanguageSetting::En => "English",
            LanguageSetting::Ko => "한국어",
            LanguageSetting::Ja => "日本語",
            LanguageSetting::ZhCn => "简体中文",
        };
        match self {
            Self::En => format!("Language: {label}"),
            Self::Ko => format!("언어: {label}"),
            Self::Ja => format!("言語: {label}"),
            Self::ZhCn => format!("语言: {label}"),
        }
    }

    pub(crate) fn toast_line_height(self, lh: f32) -> String {
        match self {
            Self::En => format!("Line height: {lh:.1}"),
            Self::Ko => format!("줄 간격: {lh:.1}"),
            Self::Ja => format!("行間: {lh:.1}"),
            Self::ZhCn => format!("行高: {lh:.1}"),
        }
    }

    pub(crate) fn toast_assets_folder(self, dir: &str) -> String {
        match self {
            Self::En => format!("Assets folder: {dir}"),
            Self::Ko => format!("이미지 폴더: {dir}"),
            Self::Ja => format!("アセットフォルダ: {dir}"),
            Self::ZhCn => format!("资源文件夹: {dir}"),
        }
    }

    pub(crate) fn toast_opened(self, path: &str) -> String {
        match self {
            Self::En => format!("Opened {path}"),
            Self::Ko => format!("열림: {path}"),
            Self::Ja => format!("開きました: {path}"),
            Self::ZhCn => format!("已打开: {path}"),
        }
    }

    pub(crate) fn toast_open_failed(self, err: &str) -> String {
        match self {
            Self::En => format!("Open failed: {err}"),
            Self::Ko => format!("열기 실패: {err}"),
            Self::Ja => format!("読み込み失敗: {err}"),
            Self::ZhCn => format!("打开失败: {err}"),
        }
    }

    pub(crate) fn toast_folder_not_found(self, path: &str) -> String {
        match self {
            Self::En => format!("Folder not found: {path}"),
            Self::Ko => format!("폴더를 찾을 수 없음: {path}"),
            Self::Ja => format!("フォルダが見つかりません: {path}"),
            Self::ZhCn => format!("未找到文件夹: {path}"),
        }
    }

    pub(crate) fn toast_workspace(self, path: &str) -> String {
        match self {
            Self::En => format!("Workspace: {path}"),
            Self::Ko => format!("워크스페이스: {path}"),
            Self::Ja => format!("ワークスペース: {path}"),
            Self::ZhCn => format!("工作区: {path}"),
        }
    }

    pub(crate) fn toast_refresh_failed(self, err: &str) -> String {
        match self {
            Self::En => format!("Refresh failed: {err}"),
            Self::Ko => format!("새로고침 실패: {err}"),
            Self::Ja => format!("更新失敗: {err}"),
            Self::ZhCn => format!("刷新失败: {err}"),
        }
    }

    pub(crate) fn toast_anchor_not_found(self, slug: &str) -> String {
        match self {
            Self::En => format!("Anchor not found: #{slug}"),
            Self::Ko => format!("앵커를 찾을 수 없음: #{slug}"),
            Self::Ja => format!("見出しアンカーが見つかりません: #{slug}"),
            Self::ZhCn => format!("未找到锚点: #{slug}"),
        }
    }

    pub(crate) fn toast_opened_browser(self, url: &str) -> String {
        match self {
            Self::En => format!("Opened browser: {url}"),
            Self::Ko => format!("브라우저에서 열림: {url}"),
            Self::Ja => format!("ブラウザで開きました: {url}"),
            Self::ZhCn => format!("已在浏览器中打开: {url}"),
        }
    }

    pub(crate) fn toast_missing_file(self, url: &str) -> String {
        match self {
            Self::En => format!("Missing file: {url}"),
            Self::Ko => format!("파일을 찾을 수 없음: {url}"),
            Self::Ja => format!("ファイルが存在しません: {url}"),
            Self::ZhCn => format!("文件不存在: {url}"),
        }
    }

    pub(crate) fn toast_link(self, url: &str) -> String {
        match self {
            Self::En => format!("Link: {url}"),
            Self::Ko => format!("링크: {url}"),
            Self::Ja => format!("リンク: {url}"),
            Self::ZhCn => format!("链接: {url}"),
        }
    }

    pub(crate) fn toast_saved(self, path: &str) -> String {
        match self {
            Self::En => format!("Saved {path}"),
            Self::Ko => format!("저장됨: {path}"),
            Self::Ja => format!("保存しました: {path}"),
            Self::ZhCn => format!("已保存: {path}"),
        }
    }

    pub(crate) fn toast_asset_save_failed(self, err: &str) -> String {
        match self {
            Self::En => format!("Asset save failed: {err}"),
            Self::Ko => format!("이미지 저장 실패: {err}"),
            Self::Ja => format!("アセット保存失敗: {err}"),
            Self::ZhCn => format!("资源保存失败: {err}"),
        }
    }

    pub(crate) fn toast_unsupported_drop(self, path: &str) -> String {
        match self {
            Self::En => format!("Unsupported drop: {path}"),
            Self::Ko => format!("지원되지 않는 파일: {path}"),
            Self::Ja => format!("未対応のファイル形式: {path}"),
            Self::ZhCn => format!("不支持的文件类型: {path}"),
        }
    }

    pub(crate) fn toast_exported_html(self, path: &str) -> String {
        match self {
            Self::En => format!("Exported HTML: {path}"),
            Self::Ko => format!("HTML 내보내기 완료: {path}"),
            Self::Ja => format!("HTML をエクスポートしました: {path}"),
            Self::ZhCn => format!("已导出 HTML: {path}"),
        }
    }

    pub(crate) fn toast_html_export_failed(self, err: &str) -> String {
        match self {
            Self::En => format!("HTML export failed: {err}"),
            Self::Ko => format!("HTML 내보내기 실패: {err}"),
            Self::Ja => format!("HTML エクスポート失敗: {err}"),
            Self::ZhCn => format!("HTML 导出失败: {err}"),
        }
    }

    pub(crate) fn toast_exported_pdf(self, path: &str) -> String {
        match self {
            Self::En => format!("Exported PDF: {path}"),
            Self::Ko => format!("PDF 내보내기 완료: {path}"),
            Self::Ja => format!("PDF をエクスポートしました: {path}"),
            Self::ZhCn => format!("已导出 PDF: {path}"),
        }
    }

    pub(crate) fn toast_pdf_write_failed(self, err: &str) -> String {
        match self {
            Self::En => format!("PDF write failed: {err}"),
            Self::Ko => format!("PDF 쓰기 실패: {err}"),
            Self::Ja => format!("PDF 書き込み失敗: {err}"),
            Self::ZhCn => format!("PDF 写入失败: {err}"),
        }
    }

    pub(crate) fn toast_pdf_export_failed(self, err: &str) -> String {
        match self {
            Self::En => format!("PDF export failed: {err}"),
            Self::Ko => format!("PDF 내보내기 실패: {err}"),
            Self::Ja => format!("PDF エクスポート失敗: {err}"),
            Self::ZhCn => format!("PDF 导出失败: {err}"),
        }
    }

    pub(crate) fn toast_prose_font(self, name: &str) -> String {
        match self {
            Self::En => format!("Prose font: {name}"),
            Self::Ko => format!("본문 폰트: {name}"),
            Self::Ja => format!("本文フォント: {name}"),
            Self::ZhCn => format!("正文字体: {name}"),
        }
    }

    pub(crate) fn toast_code_font(self, name: &str) -> String {
        match self {
            Self::En => format!("Code font: {name}"),
            Self::Ko => format!("코드 폰트: {name}"),
            Self::Ja => format!("コードフォント: {name}"),
            Self::ZhCn => format!("代码字体: {name}"),
        }
    }

    pub(crate) fn toast_font_size(self, px: u16) -> String {
        match self {
            Self::En => format!("Font size: {px}px"),
            Self::Ko => format!("글꼴 크기: {px}px"),
            Self::Ja => format!("フォントサイズ: {px}px"),
            Self::ZhCn => format!("字体大小: {px}px"),
        }
    }

    pub(crate) fn toast_font_load_warning(self, err: &str) -> String {
        match self {
            Self::En => format!("Font load warning: {err}"),
            Self::Ko => format!("폰트 로드 경고: {err}"),
            Self::Ja => format!("フォント読み込み警告: {err}"),
            Self::ZhCn => format!("字体加载警告: {err}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use penna_fs::LanguageSetting;

    use super::{Locale, parse_locale_tag, resolve_locale};

    #[test]
    fn parse_locale_tag_maps_en_and_cjk_with_english_fallback() {
        assert_eq!(parse_locale_tag("ko-KR"), Locale::Ko);
        assert_eq!(parse_locale_tag("ko_KR"), Locale::Ko);
        assert_eq!(parse_locale_tag("KO"), Locale::Ko);
        assert_eq!(parse_locale_tag("ja-JP"), Locale::Ja);
        assert_eq!(parse_locale_tag("ja_JP.UTF-8"), Locale::Ja);
        assert_eq!(parse_locale_tag("zh-CN"), Locale::ZhCn);
        assert_eq!(parse_locale_tag("zh-Hans-CN"), Locale::ZhCn);
        assert_eq!(parse_locale_tag("zh_SG"), Locale::ZhCn);
        assert_eq!(parse_locale_tag("en-US"), Locale::En);
        assert_eq!(parse_locale_tag("fr-FR"), Locale::En);
        assert_eq!(parse_locale_tag("de"), Locale::En);
        assert_eq!(parse_locale_tag(""), Locale::En);
    }

    #[test]
    fn resolve_locale_honors_explicit_overrides() {
        assert_eq!(resolve_locale(LanguageSetting::En), Locale::En);
        assert_eq!(resolve_locale(LanguageSetting::Ko), Locale::Ko);
        assert_eq!(resolve_locale(LanguageSetting::Ja), Locale::Ja);
        assert_eq!(resolve_locale(LanguageSetting::ZhCn), Locale::ZhCn);
    }
}
