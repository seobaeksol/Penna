# 기술 스택 검토 및 의사결정 기록 (Tech Stack Evaluation & ADR)

| 항목 | 내용 |
| :--- | :--- |
| **문서 ID** | `TECH-01` |
| **버전** | `v1.0` |
| **작성일** | `2026-12-17` |
| **상태** | `Ready for Kickoff` |

---

## 1. 기술 선정 원칙

1. **100% Pure Rust 지향 (Zero WebView / Zero Node.js):** Electron, Tauri(OS WebView), Headless Chromium 없이 순수 Rust 바이너리와 네이티브 GPU 파이프라인만으로 동작해야 합니다.
2. **Windows 1차 최적화 + 크로스 플랫폼 확장성:** Windows(Win32 + DirectWrite + 한글 IME)에서 완벽히 동작하는 것을 1차 기준으로 삼되, macOS/Linux 포팅을 가로막는 OS 종속 코드는 `penna-fs`와 `penna-app` 어댑터 내부로 격리합니다.
3. **도메인 코어와 UI 프레임워크 분리:** 마크다운 파싱, IR, 텍스트 버퍼, 하이라이팅, 다이어그램/수식 SVG 생성은 GUI 프레임워크 크레이트를 전혀 의존하지 않도록 설계하여 향후 UI 프레임워크 교체 비용을 최소화합니다.
4. **C/C++ 빌드 도구 의존성 최소화:** MVP에서는 순수 Rust 크레이트를 우선 채택하여 `cargo build`만으로 별도 외부 툴체인 없이 빌드 가능하게 유지합니다.

---

## 2. ADR-01: GUI 프레임워크 선정 (`GPUI` vs `Iced` vs `egui` vs `Slint`)

### 후보 비교 매트릭스

| 평가 항목 | **GPUI** (`zed-industries/gpui`) | **Iced** (`iced-rs/iced`) | **egui** (`emilk/egui`) | **Slint** (`slint-ui/slint`) |
| :--- | :--- | :--- | :--- | :--- |
| **패러다임** | 하이브리드 Retained + 선언적 스타일링 | Elm 아키텍처 (`State/Msg/Update/View`) | Immediate Mode (`eframe`) | 전용 `.slint` DSL + Rust 바인딩 |
| **렌더링 백엔드** | GPU 가속 (DirectX 11 / Metal / Vulkan) | `wgpu` + `tiny-skia` 폴백 | OpenGL / `wgpu` | Skia / FemtoVG / Software |
| **텍스트/타이포 품질** | **매우 높음** (Zed 에디터 검증, DirectWrite/CoreText) | **높음** (`cosmic-text` 기반) | 보통 (문서 타이포 미세 제어 제한) | 높음 (단, 리치 혼합 텍스트 위젯 커스텀 비용 큼) |
| **문서·에디터 구현 적합성** | **최상** (Flexbox 유사 레이아웃, 고성능 텍스트/커서 인프라) | 우수 (`rmdv` 등 뷰어 사례 존재, 커스텀 리치 텍스트는 직접 구현 필요) | 보통 (빠른 프로토타입에 유리하나 장문 편집기 UX 세련미 한계) | 보통 (고정 폼 UI에 강점, 동적 문서 블록 트리 표현 번거로움) |
| **Windows / 한글 IME** | Win32/DirectWrite 지원 (Phase 0 집중 검증 필요) | `winit` 기반 IME 지원 (자모 조합 디테일 검증 필요) | `winit` 기반 (한글 조합 UX 이슈 빈번) | 양호 |
| **라이선스** | Apache-2.0 | MIT | MIT / Apache-2.0 | GPLv3 또는 유료 상용 |

### 최종 결정: **GPUI** 선정 (Iced 폴백 전략 병행)

> [!IMPORTANT]
> **결정 (ADR-01):** 1차 GUI 프레임워크로 **GPUI** (`zed-industries/gpui`)를 채택합니다. GPU 기반 `120 FPS` 스크롤, Flexbox 유사 레이아웃으로 Antigravity급 카드/Alert/캐러셀/Split View를 구현하기 가장 적합하며, Zed 에디터 수준의 텍스트 렌더링과 에디터 컴포넌트를 활용할 수 있습니다.
>
> **안전장치 (Fallback):** Phase 0(1주차) 스파이크에서 **Windows 한글 IME 조합 입력** 또는 **API 안정성**이 치명적 블로커로 판명될 경우, 즉시 **Iced (`cosmic-text`)**로 전환합니다. 이를 위해 `penna-core`, `penna-editor`, `penna-render`, `penna-fs`는 GPUI를 일절 의존하지 않습니다.

---

## 3. ADR-02: 마크다운 파서 선정 (`pulldown-cmark` vs `comrak`)

### 후보 비교 매트릭스

| 평가 항목 | **`pulldown-cmark`** | **`comrak`** |
| :--- | :--- | :--- |
| **아키텍처** | Pull Parser (`Event` 스트림, Zero-copy 지향) | `cmark-gfm` 기반 전체 힙 AST 즉시 구축 |
| **GFM 스펙 준수** | CommonMark + GFM 표/취소선/체크리스트/각주 지원 | GitHub `cmark-gfm`과 100% 수준의 엣지 케이스 일치 |
| **소스 바이트 오프셋** | **`.into_offset_iter()`로 `(Event, Range<usize>)` 정밀 제공** | `SourcePos` (줄/열 기준) 제공 |
| **원본 보존 부분 수정** | **매우 유리** (체크박스 등 특정 바이트 범위만 외과적 치환 가능) | AST 재직렬화 시 기존 공백·들여쓰기 스타일이 정규화될 수 있음 |
| **파싱 속도 & 메모리** | 매우 빠름, 최소 할당 | 상대적으로 AST 할당 비용 존재 |

### 최종 결정: **`pulldown-cmark`** + 자체 경량 **Document IR (`penna-core`)**

- `.into_offset_iter()`가 반환하는 `Range<usize>` 바이트 오프셋을 모든 IR 노드에 저장하면,
  1. **양방향 스크롤 동기화** (에디터 줄 번호 ↔ 프리뷰 블록)를 이진 탐색으로 `O(log N)`에 처리할 수 있습니다.
  2. **Reader Mode 체크박스 토글** 시 문서 전체를 다시 쓰지 않고 해당 `[ ]` 3바이트만 `[x]`로 치환해 원본 서식을 100% 보존합니다.
  3. GitHub Alerts(`[!NOTE]`), `carousel` 블록, YAML Frontmatter 같은 확장 문법을 자체 IR 변환기에서 깔끔하게 승격 처리할 수 있습니다.

---

## 4. ADR-03: 텍스트 버퍼 & 편집 엔진 (`ropey`)

- **후보:** `String`, `GapBuffer`, **`ropey`** (B-Tree 기반 Rope).
- **선정:** **`ropey`**
  - UTF-8 네이티브이며 바이트/문자(`char`)/줄(`line`) 인덱스 변환이 모두 `O(log N)`입니다.
  - 10,000줄 이상의 대용량 문서 편집 시에도 삽입/삭제 할당 비용이 거의 일정하며, Helix 등 주요 Rust 에디터에서 검증되었습니다.
  - `pulldown-cmark` 파싱을 위해 필요한 슬라이스/스트림 순회를 빠르게 제공합니다.

---

## 5. ADR-04: 코드 신택스 하이라이팅 (`syntect` vs `tree-sitter`)

- **후보:** **`syntect`** (순수 Rust, TextMate 문법) vs `tree-sitter` (C 라이브러리 바인딩).
- **선정:** MVP에서는 **`syntect`** 채택, 트레이트 추상화로 향후 `tree-sitter` 병행 지원.
  - `syntect`는 C 컴파일러 없이 순수 Rust로 빌드되며 수십 종의 언어 문법과 테마(`base16-ocean`, `InspiredGitHub` 등)를 기본 내장할 수 있습니다.
  - `penna-render` 내부에 `trait SyntaxHighlighter`를 정의해 두어, 추후 `v1.5+`에서 더 정밀한 구문 강조가 필요하면 `tree-sitter` 백엔드를 기능 플래그(`feature = "tree-sitter"`)로 추가할 수 있습니다.

---

## 6. ADR-05: Mermaid & LaTeX 수식 순수 Rust 렌더링

브라우저/Node.js 없이 순수 Rust로 동작시키기 위해 **"텍스트 → SVG 생성 → `resvg`/`tiny-skia` 래스터라이징 → GPU 텍스처 캐시"** 단일 통합 파이프라인을 채택합니다.

### 6.1 Mermaid 다이어그램: `mermaid-rs-renderer` (`mmdr`) / `mermaid_render`
- **선정 이유:** `mermaid-cli`(Node.js + Puppeteer)의 ~300MB RAM / 2~3초 기동 오버헤드를 제거하고, 순수 Rust 그래프 레이아웃(Sugiyama/Dagre 알고리즘)으로 수 밀리초 내에 SVG를 생성합니다.
- **테마 연동:** 앱의 Light/Dark 테마 팔레트를 SVG 스타일 변수(노드 배경, 선 색상, 텍스트 컬러)로 주입하여 다크 모드에서도 이질감 없이 녹아듭니다.
- **안전 폴백:** 순수 Rust 파서가 지원하지 않는 최신 Mermaid 문법이나 문법 오류가 발생하면 패닉 없이 **원문 코드 블록 + 안내 배지**로 폴백합니다.

### 6.2 LaTeX 수식: `latex-rust` (1차) / `mitex` + Typst 수식 서브셋 (대안)
- **선정 이유:** `latex-rust`는 TeX 박스 모델을 순수 Rust로 구현하여 `STIX Two Math` 폰트 기반으로 분수, 루트, 적분, 행렬, `align`/`cases` 환경을 고품질 SVG로 출력합니다.
- **대안 검토:** Phase 0에서 `latex-rust`의 특정 LaTeX 매크로 커버리지나 폰트 번들 크기가 부족할 경우, `mitex`(LaTeX → Typst 수식 변환) 또는 `typst-layout` 수식 서브셋 조합을 대안으로 비교 평가합니다.

---

## 7. ADR-06: 보조 인프라 크레이트 선정 요약

| 역할 | 선정 크레이트 | 선정 근거 |
| :--- | :--- | :--- |
| **SVG 파싱 & 래스터화** | `usvg` + `resvg` + `tiny-skia` | 순수 Rust SVG 1.1/2.0 표준 준수, HiDPI 스케일링(`scale_factor`) 대응 선명한 RGBA 비트맵 생성 |
| **이미지 디코딩** | `image` | PNG, JPEG, WEBP, GIF 디코딩 및 썸네일 다운샘플링 지원 |
| **파일 시스템 감시** | `notify` + `notify-debouncer-mini` | Windows `ReadDirectoryChangesW` 기반 저지연 파일 변경 이벤트 수신 및 디바운싱 |
| **원자적 저장** | `tempfile` | 동일 디렉터리 내 임시 파일 생성 후 `persist()`로 안전한 원자적 교체 |
| **네이티브 파일 대화상자** | `rfd` | Windows/macOS/Linux 네이티브 열기/저장 다이얼로그 |
| **설정 직렬화** | `serde` + `toml` + `directories` | `config.toml` 파싱 및 OS 표준 앱 설정 디렉터리(`%APPDATA%\Penna`) 탐색 |
| **클립보드** | `arboard` (또는 GPUI 내장 API) | 코드 블록 복사 및 이미지 붙여넣기(`get_image`) 지원 |
| **로깅 & 에러** | `tracing` + `tracing-subscriber` + `thiserror` + `anyhow` | 크레이트 경계별 타입 안전 에러(`thiserror`)와 앱 레벨 진단 로깅 |
| **HTML/PDF 내보내기 (v1.0)** | 자체 HTML 렌더러 + `krilla` (또는 `printpdf`) | 순수 Rust PDF 벡터·폰트 임베딩 출력 |
