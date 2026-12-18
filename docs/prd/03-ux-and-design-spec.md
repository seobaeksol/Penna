# UX 및 디자인 명세서 (UX & Design Specification)

| 항목 | 내용 |
| :--- | :--- |
| **문서 ID** | `PRD-03` |
| **버전** | `v1.1` |
| **작성일** | `2026-12-17` (벤치마크 반영: `2026-12-18`) |
| **상태** | `Ready for Kickoff` |

> [!NOTE]
> **시각 기준선(Golden Visual Baseline):** 본 명세의 세부 Dark/Light 스타일 및 컴포넌트 밀도는 실제 Antigravity 뷰어 캡처를 분석한 [`DESIGN-01` (antigravity-visual-benchmark.md)](../design/antigravity-visual-benchmark.md)과 아카이브 레퍼런스(`docs/design/references/antigravity/kitchen-sink/`)를 기준으로 검증합니다.

---

## 1. 디자인 원칙 (Design Principles)

1. **Content First (콘텐츠 우선):** UI 크롬(버튼, 테두리, 아이콘)은 최소한의 시각적 무게만 차지하고, 사용자가 읽고 쓰는 **문서의 텍스트와 다이어그램이 화면의 주인공**이 되도록 합니다.
2. **Effortless Typography (숨 쉬는 타이포그래피):** 넉넉한 줄간격(`1.7`), 최적화된 한 줄 글자 수(한글 기준 38~48자, 영문 65~80자 수준인 `780px`), 문단 간 분명한 여백으로 장문의 기술 문서도 눈의 피로 없이 읽을 수 있게 합니다.
3. **Calm Chrome (차분한 인터페이스):** Antigravity 뷰어처럼 눈을 자극하는 원색을 배제하고, 중립적인 슬레이트/그레이 스케일 위에 꼭 필요한 의미론적 색상(Alerts, 링크, 포커스 링)만 절제하여 사용합니다.
4. **Instant Feedback (즉각적 피드백):** 모든 버튼 호버, 복사 완료, 체크박스 토글, 슬라이드 전환, 저장 상태 변화는 `100ms` 이내의 반응성으로 사용자에게 신뢰감을 줍니다.

---

## 2. 애플리케이션 레이아웃 및 모드 전환

### 2.1 기본 레이아웃 구조 (Split Mode 기준)

```text
+----------------------------------------------------------------------------------+
| [=]  README.md  |  01-architecture.md*  [+]              [Reader | Split | Live] | <- 탭바 & 모드 스위치
+---------------+-----------------------------------+------------------------------+
|  WORKSPACE    |   B  I  S  </>  H1  Link  Table   |  DOCUMENT PREVIEW            | <- 서식 툴바 (편집 시)
|  > docs/      |-----------------------------------+------------------------------+
|    > prd/     |   1 | # Penna Architecture        |                              |
|    * tech/    |   2 |                             |   Penna Architecture         |
|      01-..md  |   3 | > [!NOTE]                   |   ========================   |
|      02-..md  |   4 | > Pure Rust Pipeline        |   +----------------------+   |
|               |   5 |                             |   | (i) NOTE             |   |
|  OUTLINE(TOC) |   6 | ```mermaid                  |   | Pure Rust Pipeline   |   |
|  - Overview   |   7 | flowchart LR                |   +----------------------+   |
|  - Crates     |   8 |   A --> B                   |                              |
|    - Core     |   9 | ```                         |   [ A ] ---> [ B ]           |
|    - Render   |  10 |                             |                              |
+---------------+-----------------------------------+------------------------------+
|  Ln 7, Col 15 | UTF-8 | 1,420 words | Saved 16:58 | Sync: ON | Dark | Zoom 100%  | <- 상태바 (Status Bar)
+----------------------------------------------------------------------------------+
```

- **Reader Mode 진입 시:** 좌측 파일 트리(토글 가능), 중앙 편집기, 상단 서식 툴바가 부드럽게 접히며 우측 프리뷰 영역이 화면 중앙(`max-width: 780px`)으로 정렬됩니다. 우측 TOC 패널은 선택적으로 띄워둘 수 있습니다.
- **최소 창 크기:** `720 x 480 px` (Split Mode에서는 창 폭이 `900px` 미만으로 줄어들면 좌측 사이드바를 자동 접음 처리하여 가독 공간 확보).

### 2.2 읽기·편집 모드 전환 상태 머신

```mermaid
stateDiagram-v2
    [*] --> ReaderMode : "파일 열기 (기본값)"
    ReaderMode --> SplitMode : "Ctrl+E 또는 Split 클릭"
    SplitMode --> ReaderMode : "Ctrl+E 또는 Reader 클릭"
    SplitMode --> LiveHybridMode : "Live 모드 선택 (v1.0)"
    LiveHybridMode --> ReaderMode : "읽기 전용 잠금 (Ctrl+E)"
    LiveHybridMode --> SplitMode : "원문 소스 나란히 보기"

    state ReaderMode {
        [*] --> CleanReading
        CleanReading --> SurgicalCheckboxToggle : "체크박스 클릭"
        SurgicalCheckboxToggle --> CleanReading : "바이트 치환 및 자동 저장"
    }
```

---

## 3. 핵심 사용자 여정 플로우

```mermaid
flowchart LR
    Open["파일 열기 (CLI / 탐색기 / 드래그)"] --> Watch["파일 감시 및 파싱 (< 80ms)"]
    Watch --> Read["Reader Mode 열람 및 TOC 탐색"]
    Read -->|"외부(AI 등) 수정"| CheckDirty{"미저장 편집 존재?"}
    CheckDirty -->|"아니오 (Clean)"| AutoReload["자동 리로드 + 스크롤 유지"]
    CheckDirty -->|"예 (Dirty)"| ConflictBanner["충돌 해결 배너 표시"]
    Read -->|"Ctrl+E / 편집 필요"| Edit["Split Mode 진입"]
    Edit --> Assist["슬래시(/) 명령 · 툴바 · 이미지 붙여넣기"]
    Assist --> Sync["양방향 스크롤 동기화 + 비동기 Mermaid/LaTeX 렌더"]
    Sync --> Save["Ctrl+S 원자적 저장"]
```

---

## 4. 디자인 토큰 명세 (Design Tokens)

Antigravity 내장 뷰어의 차분하고 선명한 가독성을 기준으로 Light / Dark 테마 토큰을 정의합니다.

### 4.1 기본 컬러 팔레트

| 토큰 이름 | 용도 | Light Mode | Dark Mode |
| :--- | :--- | :--- | :--- |
| `bg.canvas` | 메인 문서/프리뷰 배경 | `#FFFFFF` | `#0B0D10` |
| `bg.surface` | 사이드바, 탭바, 툴바, 카드 표면 | `#F6F8FA` | `#14161A` |
| `bg.elevated` | 팝오버, 슬래시 메뉴, 모달 | `#FFFFFF` | `#1C2026` |
| `bg.code` | 코드 블록 카드 배경 | `#F3F5F8` | `#111318` |
| `bg.code_pill` | 인라인 코드 pill 배경 (`DESIGN-01`) | `#EEF1F5` | `#181C24` |
| `fg.code_pill` | 인라인 코드 pill 텍스트 (`DESIGN-01`) | `#24292F` | `#93B4E8` |
| `border.subtle` | 구분선, 표 경계, 카드 테두리 | `#E5E7EB` | `#20242C` |
| `border.focus` | 활성 입력창, 포커스 아웃라인 | `#2563EB` | `#3B82F6` |
| `text.primary` | 본문 및 제목 기본 텍스트 | `#1F2328` | `#E6EDF3` |
| `text.emphasis` | CJK 기울임/강조 구분용 서브 톤 (`DESIGN-01`) | `#4B5563` | `#B8C7DF` |
| `text.secondary` | 인용구, 부가 설명, 메타데이터 | `#57606A` | `#9CA3AF` |
| `text.muted` | 줄 번호, 비활성 탭, 완료된 작업 목록, 취소선 | `#8B949E` | `#6B7280` |
| `accent.primary` | 링크, 활성 탭/목차 인디케이터 | `#2563EB` | `#60A5FA` |
| `selection.bg` | 텍스트 드래그 선택 하이라이트 | `rgba(37,99,235,0.16)` | `rgba(96,165,250,0.24)` |

### 4.2 GitHub Alerts 5종 전용 규격

| Alert 종류 | 좌측 보더 (`3px`~`4px`) | 타이틀 컬러 | 배경 틴트 (Light) | 배경 틴트 (Dark, `DESIGN-01`) | 아이콘 의미 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `NOTE` | `#0969DA` | `#0969DA` / `#58A6FF` | `#F0F6FF` | `transparent` (보더리스, 좌측 바만 표시) | 정보 원형 아이콘 (`i`) |
| `TIP` | `#1A7F37` | `#1A7F37` / `#3FB950` | `#F0FDF4` | `transparent` (보더리스, 좌측 바만 표시) | 전구 아이콘 |
| `IMPORTANT` | `#8250DF` | `#8250DF` / `#A371F7` | `#FAF5FF` | `transparent` (보더리스, 좌측 바만 표시) | 느낌표 말풍선 |
| `WARNING` | `#9A6700` | `#9A6700` / `#D29922` | `#FFFBEB` | `transparent` (보더리스, 좌측 바만 표시) | 삼각형 경고 |
| `CAUTION` | `#CF222E` | `#CF222E` / `#F85149` | `#FEF2F2` | `transparent` (보더리스, 좌측 바만 표시) | 팔각형 위험 정지 |

### 4.3 타이포그래피 & 간격 스케일

- **기본 간격 단위:** `4px` 그리드 (`4, 8, 12, 16, 24, 32, 48px`)
- **본문 가독 폭:** `780px` 기본 (좌우 패딩 최소 `32px`)
- **번들 무료 폰트(SIL OFL 1.1) 프리셋 및 사용자 지정 폰트 (`assets/fonts/`):**
  - **본문 (`prose_font`):** `Pretendard` *(기본값)* · `Wanted Sans` · `SUIT` · `Gowun Batang` · `System` (`Malgun Gothic` → `Segoe UI`)
  - **코드/고정폭 (`mono_font`):** `JetBrains Mono` *(기본값)* · `D2Coding` · `System` (`Cascadia Mono` → `Consolas`)
  - **사용자 지정 폰트:** 상단 **Font** 바 또는 `%APPDATA%\Penna\config.toml`에서 OS 설치 폰트 패밀리명을 직접 입력하거나, `%APPDATA%\Penna\fonts\` 폴더에 `.ttf`/`.otf` 파일을 넣어 사용할 수 있습니다.

| 요소 | 크기 (`font-size`) | 굵기 (`weight`) | 줄간격 (`line-height`) | 상/하단 여백 | 비고 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `H1` | `30px` (`1.875rem`) | `700` | `1.3` | `0 / 20px` | 자동 밑줄 없음 (`---` 명시 시에만 수평선) |
| `H2` | `23px` (`1.4375rem`) | `650` | `1.35` | `32px / 14px` | 자동 밑줄 없음 (`---` 명시 시에만 수평선) |
| `H3` | `19px` (`1.1875rem`) | `600` | `1.4` | `24px / 10px` | |
| `H4`~`H6` | `16px` / `15px` / `14px` | `600` | `1.45` | `16px / 8px` | `H6`는 `text.secondary` 톤 |
| **Body** | `16px` (`1rem`) | `400` | `1.7` | 문단 간 `14px` | 사용자 설정으로 `14~22px` 조절 |
| **Frontmatter** | `13px` | `400` | `1.5` | 하단 `16px` | 외곽 카드/`METADATA` 제목 없는 2열 키-값 배치 |
| **Inline Code** | `13.5px` (`0.85em`) | `500` | inherit | 좌우 여백 `1ch`, 라운드 `4px` | `bg.code_pill` + `fg.code_pill` (보더리스) |
| **Code Block** | `13.5px` | `400` | `1.55` | 상하 `16px`, 내부 패딩 `16px` | 라운드 `8px`, `bg.code` 배경, 가로 스크롤 허용 |
| **Display Math** | 수식 기준 `16pt` | - | - | 상하 `16px` | 외곽 카드/테두리 없이 캔버스 중앙 배치 |
| **Inline Math** | 본문 비례 | - | inherit | 배경 없음 | 본문과 어울리는 이탤릭·윗첨자 수식 조판 목표 |
| **Blockquote** | `15.5px` | `400` | `1.65` | 상하 `16px`, 좌측 패딩 `16px` | 좌측 `2px`~`3px` 보더 + `text.secondary` |
| **Table** | `14.5px` | 헤더 `600` / 본문 `400` | `1.5` | 셀 패딩 `8px 12px` | 외곽 `8px` 라운드 + 내측 수직/수평 `1px` 그리드선 |

---

## 5. 주요 컴포넌트 인터랙션 스펙

1. **코드 블록:** 우측 상단에 언어 라벨과 미니멀 복사 아이콘 버튼을 배치합니다(헤더-본문 사이 무거운 가로선 생략). 클릭 시 `Copied ✓` 피드백을 1.5초간 표시합니다.
2. **Carousel 블록:** 외곽 카드 박스 없이 상단에 좌측 `Previous` 알약 버튼 · 중앙 캡슐+도트(`▬ • •`) 인디케이터 · 우측 `Next` 알약 버튼을 배치하고, 아래에 슬라이드 본문을 보더리스로 렌더링합니다. 포커스 시 좌/우 방향키 이동을 지원합니다.
3. **이미지 라이트박스:** 본문 이미지를 클릭하면 반투명 어두운 백드롭(`rgba(0,0,0,0.75)`) 위에 원본 비율로 중앙 확대 표시되며, 상단에 이미지 파일명과 원본 해상도, 닫기(`X`) 버튼을 제공합니다.
4. **체크박스 토글:** 원형 체크박스(`16px`)를 사용하며, Reader Mode에서 호버 시 포인터 커서와 함께 클릭 즉시 3바이트 치환 저장이 이루어집니다. 체크 완료(`[x]`) 항목은 전체 텍스트와 인라인 코드를 `text.muted` 톤으로 감쇠합니다.
5. **Mermaid 다이어그램 & 오류 폴백:** 콘텐츠 크기에 맞춘 차콜 표면 카드(`bg.surface`) + 모노크롬 노드로 렌더링합니다. 문법 오류 발생 시 상단에 `⚠️` 경고 배너 카드, 하단에 원문 코드 블록 카드를 2단으로 출력하며 앱은 절대 패닉하지 않습니다.
6. **각주 (Footnotes):** 본문 인라인 각주는 윗첨자 스타일(`¹`)로, 하단 각주 목록은 번호 매김(`1. ... ↩`)과 본문 위치 복귀 화살표(`↩`)로 표시합니다.
7. **슬래시 명령 팝오버:** `/` 입력 직후 커서 아래(화면 하단 공간 부족 시 위)에 최대 7개 항목이 보이는 스크롤 리스트가 뜨며, `Esc` 또는 공백 입력 시 닫힙니다.
8. **외부 변경 충돌 배너:** 상단 툴바 바로 아래에 고정(Sticky) 경고 바(`WARNING` 컬러 계열)로 표시되며 사용자가 액션을 선택하기 전까지 사라지지 않습니다.

---

## 6. 접근성 및 한글(CJK) UX 고려사항

- **키보드 중심 탐색:** 마우스 없이 단축키만으로 탭 전환, 목차 열기/항목 이동, 모드 전환, 검색창 닫기(`Esc`)가 가능해야 합니다.
- **한글 IME 조합 입력 안정성:**
  - 자모 조합 중인 글자(Preedit 상태)의 밑줄 표시와 커서 위치가 정확한 글자 폭에 맞춰 그려져야 합니다.
  - IME 조합 도중에는 불필요한 슬래시(`/`) 팝오버나 자동완성이 오동작하지 않도록 `is_composing` 상태를 체크합니다.
  - 조합이 끝난(`Commit`) 시점 또는 디바운스 간격에 맞춰 프리뷰를 갱신하여 자음/모음이 분리되어 깜빡이는 현상을 방지합니다.
- **줄바꿈 규칙:** 영문은 단어 단위(`Word Wrap`), 한글은 음절 단위 줄바꿈과 표/인라인 코드 주변 공백 처리가 자연스럽게 동작해야 합니다.
