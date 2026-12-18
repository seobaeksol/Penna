# 시스템 아키텍처 설계서 (System Architecture)

| 항목 | 내용 |
| :--- | :--- |
| **문서 ID** | `TECH-02` |
| **버전** | `v1.0` |
| **작성일** | `2026-12-17` |
| **상태** | `Ready for Kickoff` |

---

## 1. 전체 레이어드 아키텍처

Penna는 **UI 프레임워크 비의존성(GUI-Agnostic Core)**을 제1원칙으로 설계합니다. 모든 비즈니스 로직, 마크다운 IR, 텍스트 편집기, 다이어그램/수식 래스터라이저는 GUI 프레임워크(`GPUI`)를 전혀 알지 못하며, 최상위 `penna-app` 크레이트만 화면 배치와 입력 바인딩을 담당합니다.

```mermaid
flowchart TD
    subgraph AppLayer["UI Shell Layer (crates/penna-app)"]
        UI["GPUI Windows / Tabs / Split & Reader Views / Theme"]
    end

    subgraph EngineLayer["Domain & Rendering Engines"]
        Editor["crates/penna-editor (Ropey Buffer, Undo/Redo, Slash & Smart Edit)"]
        Render["crates/penna-render (Syntect, Mermaid/LaTeX->SVG->tiny-skia, LRU Cache)"]
    end

    subgraph CoreLayer["Core Domain (crates/penna-core)"]
        IR["Document IR, pulldown-cmark Parser, Alerts/Carousel/TOC, Span Edit"]
    end

    subgraph InfraLayer["OS & File Services (crates/penna-fs)"]
        FS["Atomic Save, notify Watcher, Assets Dir, config.toml"]
    end

    UI --> Editor
    UI --> Render
    UI --> IR
    UI --> FS
    Editor --> IR
    Render --> IR
    Render --> FS
```

---

## 2. Cargo Workspace 크레이트 분할 설계

| 크레이트 | 의존 대상 | 책임 범위 | 금지 사항 |
| :--- | :--- | :--- | :--- |
| `penna-core` | `pulldown-cmark`, `serde` | 마크다운 파싱, `DocumentIr` 생성, GitHub Alerts/Carousel/Frontmatter 승격, TOC 트리 추출, 바이트 `Range<usize>` 기반 외과적 편집 | 파일 I/O, GPU/GUI 크레이트 의존 금지 |
| `penna-editor` | `penna-core`, `ropey` | 텍스트 버퍼, 다중 커서/선택, Undo/Redo 트랜잭션, 스마트 리스트/래핑, 슬래시 명령 텍스트 삽입, 줄 번호 ↔ 오프셋 변환 | GUI 이벤트 루프 직접 의존 금지 |
| `penna-render` | `penna-core`, `syntect`, `resvg`, `tiny-skia`, `image` | 코드 하이라이팅, Mermaid/LaTeX → SVG → RGBA 비트맵 변환, 이미지 디코딩, 백그라운드 워커 풀 및 LRU 텍스처 캐시 | UI 프레임워크 위젯 타입 반환 금지 (순수 RGBA/스타일 스팬 반환) |
| `penna-fs` | `notify`, `tempfile`, `toml`, `directories` | 안전 파일 읽기/원자적 쓰기, 외부 변경 감시 및 해시 검증, `./assets/` 이미지 저장, `config.toml` 관리 | 마크다운 문법 파싱 금지 |
| `penna-app` | 위 4개 크레이트 + `gpui` | 데스크톱 윈도우, 멀티 탭, Reader/Split/Live 뷰 렌더링, 스크롤 동기화, 단축키, 클립보드, 다이얼로그 | 파싱·편집 비즈니스 로직 직접 작성 금지 |

---

## 3. 핵심 도메인 데이터 모델 (`penna-core` / `penna-render`)

모든 블록과 인라인 노드는 원본 마크다운 텍스트의 바이트 구간인 `source_span: Range<usize>`와 증분 리렌더링·캐시 식별을 위한 `block_id: u64`를 보유합니다.

```rust
use std::ops::Range;

/// 파싱된 마크다운 문서 전체 표현 (Document Intermediate Representation)
#[derive(Debug, Clone)]
pub struct DocumentIr {
    pub frontmatter: Option<Frontmatter>,
    pub blocks: Vec<BlockNode>,
    pub toc: Vec<TocItem>,
    /// 앵커 ID -> blocks 인덱스 매핑용 (문서 내 링크 점프)
    pub anchors: Vec<(String, usize)>,
}

#[derive(Debug, Clone)]
pub struct Frontmatter {
    pub raw: String,
    pub entries: Vec<(String, String)>,
    pub source_span: Range<usize>,
}

#[derive(Debug, Clone)]
pub struct BlockNode {
    /// 블록 내용 + 순번 기반 안정 해시 (증분 UI diff 및 캐시 키)
    pub id: u64,
    pub source_span: Range<usize>,
    pub kind: BlockKind,
}

#[derive(Debug, Clone)]
pub enum BlockKind {
    Heading {
        level: u8,
        slug: String,
        inlines: Vec<InlineNode>,
    },
    Paragraph(Vec<InlineNode>),
    Alert {
        kind: AlertKind,
        blocks: Vec<BlockNode>,
    },
    BlockQuote(Vec<BlockNode>),
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    MathBlock {
        latex: String,
    },
    MermaidBlock {
        source: String,
    },
    Carousel {
        slides: Vec<CarouselSlide>,
    },
    List {
        ordered: bool,
        start_number: u64,
        items: Vec<ListItem>,
    },
    Table {
        alignments: Vec<ColumnAlign>,
        headers: Vec<Vec<InlineNode>>,
        rows: Vec<Vec<Vec<InlineNode>>>,
    },
    ThematicBreak,
    HtmlBlock(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

#[derive(Debug, Clone)]
pub struct ListItem {
    /// Some(true)=완료, Some(false)=미완료, None=일반 리스트
    pub checked: Option<bool>,
    /// `[ ]` 또는 `[x]`가 위치한 원본 바이트 범위 (Surgical Edit 용도)
    pub checkbox_span: Option<Range<usize>>,
    pub blocks: Vec<BlockNode>,
}

#[derive(Debug, Clone)]
pub struct CarouselSlide {
    pub index: usize,
    pub blocks: Vec<BlockNode>,
}

#[derive(Debug, Clone)]
pub struct TocItem {
    pub level: u8,
    pub title: String,
    pub slug: String,
    pub source_span: Range<usize>,
}
```

### 비동기 래스터 에셋 캐시 키 (`penna-render`)

Mermaid, LaTeX, 로컬 이미지는 아래 불변 키로 LRU 캐싱하여 테마 전환·창 크기 조절 시에도 불필요한 재렌더링을 막고 즉각 재사용합니다.

```rust
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct RenderAssetKey {
    pub kind: AssetKind,          // Mermaid | MathBlock | MathInline | LocalImage
    pub content_hash: u64,        // 원문 소스 또는 파일 경로+mtime 해시
    pub theme_variant: ThemeMode, // Light | Dark
    pub scale_x100: u16,          // HiDPI 배율 (예: 150 = 1.5x)
    pub max_width_px: u32,        // 레이아웃 폭 변경 대응
}
```

---

## 4. 편집 · 파싱 · 비동기 렌더링 파이프라인

사용자가 타이핑할 때 무거운 작업(Mermaid 레이아웃, LaTeX 수식 조판, 대용량 이미지 디코딩)이 **절대 UI 스레드를 블로킹하지 않도록** 아래와 같이 스레드를 분리합니다.

```mermaid
sequenceDiagram
    participant User as 사용자 입력
    participant UI as penna-app (UI 스레드)
    participant Ed as penna-editor (Ropey)
    participant Core as penna-core (Parser)
    participant Pool as penna-render (워커 풀)

    User->>UI: 키 입력 (예: 문자/Enter)
    UI->>Ed: apply_edit(delta) [즉시 < 1ms]
    Ed-->>UI: 에디터 버퍼 즉시 리페인트 (< 16ms)

    Note over UI,Core: 50~80ms 디바운스 후 백그라운드 파싱 트리거
    UI->>Core: parse_ir(snapshot_rope)
    Core-->>UI: DocumentIr + BlockId Diff
    UI->>UI: 텍스트/표/Alert 블록 즉시 레이아웃 갱신

    loop 미캐시 Mermaid / Math / Image 블록
        UI->>Pool: RenderJob(RenderAssetKey, source)
        Note over Pool: 백그라운드 스레드에서 SVG 생성 및 tiny-skia 래스터화
        Pool-->>UI: AssetReady(RenderAssetKey, Arc<RgbaImage>)
        UI->>UI: 플레이스홀더를 선명한 텍스처로 교체
    end
```

---

## 5. 핵심 메커니즘 상세 설계

### 5.1 양방향 스크롤 동기화 (Split Mode)
1. **에디터 → 프리뷰:** 현재 에디터 뷰포트 최상단 줄 번호 `top_line`을 `ropey::Rope::line_to_byte(top_line)`로 바이트 오프셋 `b`로 변환합니다.
2. `DocumentIr.blocks`는 `source_span.start` 오름차순으로 정렬되어 있으므로 **이진 탐색(`partition_point`)**으로 `b`를 포함하는 블록 `i`를 `O(log N)`에 찾습니다.
3. 블록 `i` 내부에서의 진행률 `ratio = (b - block.start) / (block.end - block.start)`를 계산해 프리뷰 스크롤 오프셋을 `block_y + ratio * block_height`로 선형 보간합니다.
4. **프리뷰 → 에디터:** 반대로 프리뷰 최상단 가시 블록 `j`의 픽셀 진행률로부터 대응 바이트 오프셋을 역산해 에디터 줄로 이동합니다.
5. **무한 루프 방지:** 한쪽 스크롤 이벤트가 상대방을 움직일 때 `sync_guard_source` 플래그로 1프레임 반사 이벤트를 무시합니다.

### 5.2 외과적 편집 (Surgical Edit — Reader Mode 체크박스 토글)
- 사용자가 Reader Mode에서 체크박스(`ListItem.checkbox_span`)를 클릭하면:
  1. `penna-core::toggle_checkbox(&rope, checkbox_span)`이 원본의 정확히 3바이트 구간(`[ ]` ↔ `[x]`)만 확인 후 교체합니다.
  2. 문서의 나머지 공백, 줄바꿈 스타일(`CRLF`/`LF`), 주석, 들여쓰기는 1비트도 건드리지 않습니다.
  3. `penna-fs::atomic_write()`로 즉시 저장(또는Dirty 플래그 정책에 따라 반영)하고, 파일 감시자가 자기 자신의 저장 이벤트를 무시하도록 `last_self_write_hash`를 기록합니다.

### 5.3 외부 파일 변경 처리 (AI 에이전트 협업)
1. `notify`가 파일 수정 이벤트를 전달하면 `200ms` 디바운싱 후 파일의 `blake3` (또는 SHA-256) 해시를 계산합니다.
2. 해시가 `last_self_write_hash`와 같으면 **자기 저장 이벤트**로 간주해 무시합니다.
3. 해시가 다를 때:
   - `editor.is_dirty() == false`: 디스크 내용을 읽어 `DocumentIr`을 재파싱하고 스크롤 비율/앵커를 보존하며 자동 리로드합니다.
   - `editor.is_dirty() == true`: 버퍼를 덮어쓰지 않고 UI 상단에 **충돌 배너**를 활성화합니다.

---

## 6. 성능 및 메모리 최적화 전략

1. **블록 단위 가상 스크롤 (Virtualized Document List):** `DocumentIr.blocks` 전체를 한 번에 픽셀 위젯으로 전개하지 않고, 뷰포트 위아래 여유 버퍼(예: `+-800px`) 내의 블록만 GPUI 요소로 마운트하여 10,000줄 문서에서도 `120 FPS`를 유지합니다.
2. **LRU 래스터 캐시 상한선:** `penna-render`의 비트맵 캐시 총량을 `128MB`로 제한하고, 초과 시 최근 미사용(LRU) 텍스처부터 자동 해제합니다.
3. **고해상도 이미지 다운샘플링:** 4K/8K 로컬 이미지는 프리뷰 폭(`max_width_px * scale_factor`)에 맞게 디코딩 시점에 리사이징한 썸네일을 본문용으로 캐싱하고, 원본 해상도는 라이트박스 클릭 시에만 로드합니다.
4. **파싱 스냅샷 경량화:** `ropey::Rope`는 `Clone`이 `O(1)`(내부 Arc 공유 스냅샷)이므로 백그라운드 파싱 스레드로 문서를 복사 비용 없이 안전하게 넘길 수 있습니다.
