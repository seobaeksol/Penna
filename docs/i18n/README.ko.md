<div align="center">
  <img src="../../assets/icons/penna.svg" alt="Penna Icon" width="88" height="88" />
  <h1>Penna</h1>
  <p><strong>100% Pure-Rust Native Markdown Viewer &amp; Editor for Windows (Zero WebView · Zero Electron)</strong></p>
  <p>깃털처럼 가볍고 우아한 순수 Rust 네이티브 마크다운 뷰어 &amp; 에디터</p>

  <p>
    <a href="https://github.com/seobaeksol/Penna/releases/latest"><img src="https://img.shields.io/github/v/release/seobaeksol/Penna?label=release&color=2563eb" alt="Latest Release" /></a>
    <a href="https://github.com/seobaeksol/Penna/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seobaeksol/Penna/ci.yml?branch=main&label=CI" alt="CI Status" /></a>
    <a href="../../LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License" /></a>
    <img src="https://img.shields.io/badge/rust-1.98%2B-orange.svg" alt="Rust 1.98+" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6.svg" alt="Windows x64" />
  </p>

  <p>
    <a href="../../README.md">English</a> ·
    <strong>한국어</strong> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh-CN.md">简体中文</a>
  </p>
</div>

<p align="center">
  <img src="../images/penna-workspace-dark.png" alt="Penna Compact Workspace View" width="90%" />
</p>

---

**Penna** (라틴어 *깃털 · 깃펜*)는 Electron·WebView·Node.js 런타임 없이 **단일 네이티브 바이너리(`~20 MiB`)**로 동작하는 고성능 마크다운 뷰어이자 에디터입니다.  
기술 문서, PRD, 노트를 읽고 쓰며, 외부 AI 코딩 에이전트가 수정한 마크다운 파일의 변경 사항도 충돌 없이 실시간으로 반영합니다.

---

## 다운로드 및 설치 (Windows x64)

[GitHub Releases](https://github.com/seobaeksol/Penna/releases/latest)에서 용도에 맞는 배포 방식을 선택해 다운로드하세요.

| 배포 방식 | 파일명 | 특징 및 권장 대상 |
| :--- | :--- | :--- |
| **Windows 인스톨러** *(권장)* | `Penna-1.1.0-Setup-x64.exe` | Inno Setup 7 기반 4개국어(영어/한국어/일본어/중국어 간체) 설치 마법사, `.md`/`.markdown` 파일 연결, 시작 메뉴 바로 가기, `PATH` CLI 등록, 자동 제거 지원 (`%APPDATA%\Penna\config.toml`) |
| **포터블 무설치 (Portable ZIP)** | `Penna-1.1.0-Portable-x64.zip` | 압축 해제 후 즉시 `penna.exe` 실행. 동봉된 `penna.portable` 마커 덕분에 설정(`config.toml`)과 사용자 폰트(`fonts\`)가 모두 폴더 내부에 자체 저장됨 |

### 체크섬 검증 (`SHA256SUMS.txt`)

```powershell
Get-FileHash .\Penna-1.1.0-Setup-x64.exe -Algorithm SHA256
Get-FileHash .\Penna-1.1.0-Portable-x64.zip -Algorithm SHA256
```

---

## 주요 기능

- **100% Pure Rust & GPU 가속 UI:** `iced 0.14.0` (`wgpu` / `tiny-skia`) 기반의 네이티브 렌더링과 `< 25 MiB` 단일 바이너리.
- **리치 마크다운 완벽 지원:**
  - 표준 **GFM**(표 정렬, 작업 목록 체크박스, 각주, 취소선) + **YAML Frontmatter**
  - **GitHub Alerts** (`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`)
  - **LaTeX 수식** (`latex-rust` -> SVG -> `tiny-skia`) & 통화 기호(`$100`) 오탐 방지
  - **Mermaid 다이어그램** (`mermaid-rs-renderer`: Flowchart, Sequence, State, Class, ER, XY Chart, Pie) 및 오류 시 안전 폴백 배지
  - **Antigravity Carousel** (`carousel` 슬라이드 블록), **`syntect` 구문 강조**, **로컬 이미지 Lightbox**
- **3가지 읽기 / 편집 모드 + 한글 2벌식 IME:**
  - **Reader Mode:** 체크박스 클릭 시 공백·들여쓰기·`CRLF`/`LF`를 훼손하지 않고 3바이트(`[ ]` <-> `[x]`)만 외과적 치환.
  - **Split Mode:** `ropey` 기반 초고속 에디터 + 슬래시 스니펫 툴바 + 실시간 프리뷰.
  - **Live Hybrid Mode:** 블록 클릭 인라인 편집 및 마크다운 표 행/열 추가·정렬 도우미 제공.
- **OS 시스템 언어 자동 감지 (`en` / `ko` / `ja` / `zh-CN`):**
  - 실행 시 OS 로캘에 맞춰 UI 언어를 자동 선택하며(미지원 언어는 영어 기본), `Settings -> Appearance`에서 언제든 수동 변경 가능합니다.
- **모던 워크스페이스 UX:**
  - VS Code / Zed 스타일 **Compact 타이틀바** 기본 적용 (설정에서 **Native OS 타이틀바** 전환 가능)
  - **외부 변경 감시 (`notify` + `blake3`):** 자체 저장 에코를 필터링하고 외부 변경 시 자동 리로드 또는 충돌 해결 배너 표시
  - **원클릭 내보내기:** 독립 실행형 **HTML5** 및 다중 페이지 **A4 PDF** 내보내기

<p align="center">
  <img src="../images/penna-rich-markdown-dark.png" alt="Rich Markdown Alerts Rendering" width="48%" />
  <img src="../images/penna-settings-dark.png" alt="Settings Modal" width="48%" />
</p>

---

## 주요 단축키

| 단축키 | 동작 |
| :--- | :--- |
| `Ctrl+O` / `Ctrl+Shift+O` | 파일 열기 / 워크스페이스 폴더 열기 |
| `Ctrl+P` | Quick Open (워크스페이스 내 퍼지 파일 검색) |
| `Ctrl+N` / `Ctrl+Shift+T` | 새 탭 / 최근 닫은 탭 다시 열기 |
| `Ctrl+E` | Reader / Split 모드 전환 |
| `Ctrl+S` / `Ctrl+Shift+S` | 저장 / 다른 이름으로 저장 |
| `Ctrl+F` / `Ctrl+H` | 문서 내 찾기 / 바꾸기 |
| `Ctrl+B` / `Ctrl+Shift+L` | 좌측 파일 트리 / 우측 목차(TOC) 토글 |
| `Ctrl+,` | 설정창 (`Settings`) 열기 |

---

## 번들 폰트 (SIL OFL 1.1) 및 사용자 폰트

- **본문 기본:** `Pretendard` (옵션: `Wanted Sans`, `SUIT`, `Gowun Batang`, `System`)
- **코드 기본:** `JetBrains Mono` (옵션: `D2Coding`, `System`)
- **사용자 지정 폰트:** 설치 버전은 `%APPDATA%\Penna\fonts\`, 포터블 버전은 실행 폴더 내 `fonts\`에 `.ttf`/`.otf` 파일을 넣고 `Settings -> Typography`에서 지정할 수 있습니다.

---

## 아키텍처 & 소스 빌드

Penna는 엄격한 **5-크레이트 단방향 경계**(`TECH-02`)와 `#![forbid(unsafe_code)]`(도메인 크레이트 전체)를 유지합니다.

| 크레이트 | 책임 |
| :--- | :--- |
| `penna-core` | `DocumentIr`, `pulldown-cmark` 파서, Alerts/Carousel/Frontmatter/TOC, 바이트 스팬 외과적 편집 |
| `penna-editor` | `ropey` 텍스트 버퍼, Undo/Redo, 표 도우미, 슬래시 명령, 검색/바꾸기 |
| `penna-render` | `syntect`, 순수 Rust Mermaid/LaTeX -> SVG -> `tiny-skia` 래스터화, `128 MB` LRU 캐시, HTML/PDF 내보내기 |
| `penna-fs` | 원자적 저장(`tempfile`), `notify` + `blake3` 외부 변경 감시, Portable/AppData `config.toml`, 워크스페이스 스캔 |
| `penna-app` | `iced 0.14.0` GPU UI 셸, Compact 타이틀바, 멀티 탭, `rfd` 네이티브 다이얼로그, 런타임 다국어 지원 |

### 빌드 및 검증 (Windows PowerShell)

```powershell
# 툴체인·Windows SDK 환경 점검
.\scripts\cargo-msvc.cmd check-env

# 포맷, Clippy(-D warnings), 전체 테스트, cargo doc, 아키텍처 경계 검증
.\scripts\cargo-msvc.cmd verify

# 헤드리스 UI 스냅샷(19종) 캡처
.\scripts\cargo-msvc.cmd ui-capture

# Release 빌드 + Windows Installer(.exe) + Portable ZIP(.zip) + SHA256SUMS.txt 생성
.\scripts\cargo-msvc.cmd dist
```

---

## 설계 문서 인덱스 (영문)

| 구분 | 문서 ID | 파일 |
| :--- | :--- | :--- |
| 제품 기획 | `PRD-01` | [01-product-overview.md](../prd/01-product-overview.md) |
| 기능 명세 | `PRD-02` | [02-functional-spec.md](../prd/02-functional-spec.md) |
| UX & 디자인 토큰 | `PRD-03` | [03-ux-and-design-spec.md](../prd/03-ux-and-design-spec.md) |
| 시각 벤치마크 | `DESIGN-01` | [antigravity-visual-benchmark.md](../design/antigravity-visual-benchmark.md) |
| 기술 검토 & ADR | `TECH-01` | [01-tech-stack-evaluation.md](../tech/01-tech-stack-evaluation.md) |
| 시스템 아키텍처 | `TECH-02` | [02-system-architecture.md](../tech/02-system-architecture.md) |
| 구현 로드맵 | `TECH-03` | [03-implementation-roadmap.md](../tech/03-implementation-roadmap.md) |

---

## 기여 및 라이선스

- 기여 가이드: [CONTRIBUTING.md](../../CONTRIBUTING.md)
- 변경 이력: [CHANGELOG.md](../../CHANGELOG.md)
- 보안 취약점 제보: [SECURITY.md](../../SECURITY.md)
- 라이선스: Dual-licensed under [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE). 번들 폰트는 `assets/fonts/` 내 각 SIL OFL 1.1 라이선스를 따릅니다.
