# Antigravity 시각 벤치마크 & 갭 분석 명세서 (`DESIGN-01`)

| 항목 | 내용 |
| :--- | :--- |
| **문서 ID** | `DESIGN-01` |
| **버전** | `v1.0` |
| **작성일** | `2026-12-18` |
| **기준 픽스처** | [`tests/fixtures/kitchen-sink.md`](../../tests/fixtures/kitchen-sink.md) |
| **기준 뷰어** | Google Antigravity 내장 마크다운 뷰어 (Dark Mode) |
| **상호 검증 도구** | `.\scripts\cargo-msvc.cmd ui-capture` → `target\ui-captures\` |

> [!NOTE]
> 이 문서는 Google Antigravity에서 [`tests/fixtures/kitchen-sink.md`](../../tests/fixtures/kitchen-sink.md)를 실제로 렌더링한 4장의 레퍼런스 캡처를 프로젝트 내에 정식 아카이빙·인덱싱하고, 현재 Penna (`penna-app` / `penna-render`) 출력물과 1:1 비교해 **정량·시각 갭(Gap) 및 개선 우선순위**를 정의한 단일 시각 기준선(Golden Visual Baseline)입니다.

---

## 1. 기준 이미지 인덱스 (Reference Index)

원본 레퍼런스 이미지는 문서 흐름 순서대로 [`docs/design/references/antigravity/kitchen-sink/`](references/antigravity/kitchen-sink/)에 보관합니다.

| ID | 아카이브 파일 | 포괄 섹션 (`kitchen-sink.md`) | 핵심 검증 포인트 | 대응 `ui-capture` 출력 |
| :--- | :--- | :--- | :--- | :--- |
| `REF-01` | [01-frontmatter-headings-alerts.jpg](references/antigravity/kitchen-sink/01-frontmatter-headings-alerts.jpg) | YAML Frontmatter · `H1`–`H6` · `1. GitHub Alerts` (5종 + 소문자 + 중첩) | 보더리스 Frontmatter 2열 배치, 밑줄 없는 `H1`/`H2`, 윗첨자 각주(`1`), 카드 배경 없는 좌측 3px Alert 바 | `01-reader-dark-top-wgpu.png`, `02-reader-dark-alerts-wgpu.png` |
| `REF-02` | [02-tables-tasks-code.png](references/antigravity/kitchen-sink/02-tables-tasks-code.png) | `2. GFM 표 및 정렬` · `3. 작업 목록 및 중첩 인용구` · `4. 코드 블록` | 표 수직/수평 내측 그리드선, 원형 체크박스 + 완료 항목 뮤트 감쇠, 미니멀 아이콘 `[Copy]` 코드 카드 | `03-reader-dark-table-tasks-wgpu.png`, `04-reader-dark-code-math-wgpu.png` |
| `REF-03` | [03-math-mermaid.png](references/antigravity/kitchen-sink/03-math-mermaid.png) | `5. LaTeX 수식 및 통화 오탐 방지` · `6. Mermaid` (Flowchart · Sequence · State 상단) | 인라인 수식 실조판(이탤릭·윗첨자), 카드 없는 블록 수식, 콘텐츠 맞춤 차콜 Mermaid 카드, 모노크롬 노드·단일행 라벨 | `04-reader-dark-code-math-wgpu.png`, `05-reader-dark-mermaid-wgpu.png` |
| `REF-04` | [04-mermaid-fallback-carousel-footnote.png](references/antigravity/kitchen-sink/04-mermaid-fallback-carousel-footnote.png) | `6. Mermaid` (State 하단 · 오류 폴백) · `7. Antigravity Carousel` · 각주 | 구문 오류 `⚠️` 배너 + 하단 원문 코드 블록 2단 폴백, 보더리스 Carousel (`Previous` · `▬ • •` · `Next`), 번호 매김 각주 + `↩` | `06-reader-dark-carousel-wgpu.png` |

---

## 2. 기준 스크린샷 갤러리 (Reference Gallery)

### `REF-01` — Frontmatter · Headings (`H1`–`H6`) · GitHub Alerts

![REF-01: Frontmatter, Headings, and GitHub Alerts](references/antigravity/kitchen-sink/01-frontmatter-headings-alerts.jpg)

- 상단 Frontmatter가 별도 박스나 `METADATA` 라벨 없이 깔끔한 키-값 2열로 시작합니다.
- `H1`–`H6`에는 자동 하단 밑줄이 없고, 명시적 `---` 수평선만 제목 섹션 전환부 아래에 그려집니다.
- GitHub Alerts 5종은 Dark 배경에서 사각형 박스 테두리·배경 틴트 없이 좌측 컬러 바 + 대문자 타이틀로만 구분됩니다.

### `REF-02` — GFM 표 · 작업 목록 & 중첩 인용구 · 코드 블록

![REF-02: GFM Tables, Task Lists, Nested Blockquotes, and Code Blocks](references/antigravity/kitchen-sink/02-tables-tasks-code.png)

- 표 외곽뿐 아니라 열 사이에도 얇은 세로 경계선이 존재하며, 행 배경은 줄무늬 없이 균일합니다.
- 완료된 체크박스(`[x]`)는 원형 체크 아이콘과 함께 항목 전체 텍스트(`rustc 1.98.1 도구체인 고정`, `워크스페이스 5-크레이트 경계 분리`)가 뮤트 회색으로 감쇠됩니다.
- 코드 블록 상단 바에는 언어 라벨과 우측 미니멀 복사 아이콘만 있으며 헤더와 코드 사이 가로 구분선이 없습니다.

### `REF-03` — LaTeX 수식 · 통화 오탐 방지 · Mermaid 다이어그램

![REF-03: Inline and Display Math, Mermaid Flowchart and Sequence Diagram](references/antigravity/kitchen-sink/03-math-mermaid.png)

- 인라인 수식(`$E = mc^2$`, `$a^2 + b^2 = c^2$`)이 모노스페이스 코드 알약이 아닌 세리프 이탤릭 + 윗첨자 수식으로 본문에 자연스럽게 조판됩니다.
- 블록 수식(근의 공식, 가우스 적분)은 테두리·카드 없이 캔버스 중앙에 직접 배치됩니다.
- Mermaid 카드 폭이 캔버스 전체(`780px`)로 억지 확장되지 않고 다이어그램 실제 너비(`flowchart`, `sequenceDiagram`, `stateDiagram`)에 맞춰 타이트하게 감싸집니다.

### `REF-04` — Mermaid 문법 오류 폴백 · Antigravity Carousel · 각주

![REF-04: Mermaid Error Fallback, Antigravity Carousel, and Footnote Return](references/antigravity/kitchen-sink/04-mermaid-fallback-carousel-footnote.png)

- `flowchart INVALID_SYNTAX` 오류 시 상단 `⚠️ Failed to render Mermaid diagram: ...` 배너 카드와 하단 원문 코드 블록 카드가 2단으로 출력됩니다.
- `7. Antigravity Carousel 블록`은 외곽 박스나 `CAROUSEL` 라벨 없이 상단 `[Previous]  ▬ • •  [Next]` 내비게이션 행 + 본문으로 구성됩니다.
- 각주는 `1. 각주 테스트: pulldown-cmark 의 GFM Footnotes 확장으로 파싱됩니다. ↩` 형식으로 복귀 화살표(`↩`)가 포함됩니다.

---

## 3. 컴포넌트별 정밀 시각 분석 (12개 요소)

Antigravity 뷰어(`REF-01`–`REF-04`)를 Penna의 현재 `cargo ui-capture` 출력(`01`–`06`)과 대조해 도출한 12가지 핵심 디자인 규칙입니다.

1. **캔버스·표면 계층 (Borderless-First 원칙):**
   - Antigravity는 순수 검정에 가까운 옵시디언 배경(`#0A0B0E`~`#0D0F12`)을 캔버스로 사용하고, 의미 있는 경계가 꼭 필요한 요소(표, 코드 블록, Mermaid 다이어그램 카드, 오류 폴백 배너)에만 `#14161A` 표면색과 `#20242C` 1px 헤어라인을 적용합니다.
   - 반면 현재 Penna는 Frontmatter, 블록 수식, Carousel, Alerts까지 모두 카드 박스/보더를 두르고 있어 화면 밀도가 상대적으로 무겁습니다.
2. **YAML Frontmatter (`REF-01`):**
   - **Antigravity:** 외곽 카드 테두리·`METADATA` 제목 없이 좌측 뮤트 고정폭 키(`title`, `author`, `date`, `tags`) + 우측 밝은 본문 값 2열만 간결하게 렌더링한 뒤 명시적 `---`로 본문과 분리됩니다.
   - **현재 Penna:** `METADATA` 헤더를 포함한 라운드 카드 박스로 감싸져 있습니다.
3. **제목 계층 `H1`–`H6` 및 구분선 (`REF-01`):**
   - **Antigravity:** `H1`과 `H2`에 자동 하단 밑줄이 없고, 마크다운 원문의 `---` (`ThematicBreak`) 위치에만 얇은 가로선이 그려집니다. 각주 참조 `[^1]`는 `[1]` 문자 대신 윗첨자 `1`로 렌더링됩니다.
   - **현재 Penna:** `render_heading()`에서 `level <= 2`일 때마다 자동으로 `rule::horizontal(1)`을 삽입해 구분선이 과다하게 반복됩니다.
4. **인라인 타이포그래피 — 코드 pill · 취소선 · 인라인 수식 (`REF-01`, `REF-02`, `REF-03`):**
   - **Antigravity 인라인 코드:** 1px 테두리 없이 부드러운 어두운 블루-슬레이트 배경(`#181C24`) 위에 차분한 슬레이트 블루 텍스트(`#93B4E8`)를 배치합니다.
   - **Antigravity 인라인 수식:** `$E = mc^2$`, `$a^2 + b^2 = c^2$`가 코드 알약 배경 없이 본문 안에서 이탤릭·윗첨자로 자연스럽게 조판됩니다.
   - **현재 Penna:** 인라인 코드에 1px 테두리가 있고, `MathInline`도 모노스페이스 알약(pill)으로 대체 렌더링됩니다(통화 오탐 방지 `$100` / `\$50` / `$ 200` 보존은 동일하게 정상 동작).
5. **GitHub Alerts 5종 (`REF-01`):**
   - **Antigravity:** Dark 모드에서 사각형 배경 틴트와 외곽 보더를 쓰지 않고, 좌측 `3px` 시맨틱 컬러 바 + 컬러 대문자 라벨(`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`) + 캔버스 위 본문만 배치해 시각적 노이즈를 최소화합니다.
   - **현재 Penna:** Dark 모드에서도 5% 틴트 배경이 있는 직사각형 카드로 감쌉니다.
6. **GFM 표 (`REF-02`):**
   - **Antigravity:** `8px` 라운드 외곽 테두리, 헤더 행의 미세 배경(`#14161B`), **행 구분선 + 열 사이 수직 구분선(`1px` `#1E222A`)**이 함께 표시되며 홀/짝수 줄무늬 없이 행 배경이 균일합니다.
   - **현재 Penna:** 가로 구분선과 짝수 행 미세 스트라이프(`bg_table_stripe`)만 있고 열 사이 수직 구분선이 없습니다.
7. **작업 목록 & 중첩 인용구 (`REF-02`):**
   - **Antigravity:** **원형 체크박스**를 사용하며, 체크 완료(`[x]`) 항목은 체크 아이콘과 **항목 전체 텍스트·인라인 코드가 함께 뮤트 회색(`#6B7280`)으로 감쇠**되어 미완료 항목(`[ ]`)과 한눈에 구분됩니다. 중첩 인용구는 얇은 `2px` 좌측 세로선으로 컴팩트하게 표현됩니다.
   - **현재 Penna:** 사각형 체크박스를 사용하며 완료 항목 텍스트가 미완료 항목과 동일한 밝기로 유지됩니다.
8. **코드 블록 (`REF-02`):**
   - **Antigravity:** `#111318` 어두운 카드 상단에 언어명과 우측 미니멀 복사 아이콘(헤더와 코드 사이 구분선 생략)만 배치하고, 고대비 구문 강조(시안 키워드/타입, 노랑 심볼, 주황 매크로, 초록 문자열, 마젠타 TOML 키)를 사용합니다.
   - **현재 Penna:** 헤더-본문 사이 가로 구분선과 텍스트 `[Copy]` 아웃라인 버튼이 있고, TOML 키 강조 대비가 상대적으로 옅습니다.
9. **블록 LaTeX 수식 (`REF-03`):**
   - **Antigravity:** 이차방정식 근의 공식과 적분 수식을 카드 배경·보더 없이 캔버스 중앙에 여백과 함께 직접 띄웁니다.
   - **현재 Penna:** 수식 이미지 자체(래스터 품질)는 선명하지만 `bordered_box(theme.bg_surface, theme.border_subtle, 8.0, 1.0)` 카드로 감싸져 있습니다.
10. **Mermaid 다이어그램 & 오류 폴백 (`REF-03`, `REF-04`):**
    - **Antigravity 다이어그램:** 카드 너비를 `width: Length::Fill`로 늘리지 않고 다이어그램 실제 크기에 맞춰 감싸며, 모노크롬 다크 노드(`#1E2128`) + 중립 회색 테두리(`#3A3F4B`), 얇은 회색 화살표, 시퀀스 다이어그램 라벨 한 줄(`즉시 버퍼 반영 (< 16ms)`)을 유지합니다.
    - **Antigravity 오류 폴백 (`REF-04`):** `flowchart INVALID_SYNTAX` 입력 시 상단 `⚠️` 오류 설명 카드 + 하단 원문 코드 블록 2단 구조로 안전하게 폴백합니다.
    - **현재 Penna (`penna-render` 갭):**
      1. `mermaid-rs-renderer 0.3.1`가 `flowchart INVALID_SYNTAX`를 문법 오류로 거부하지 않고 노드 `A -> ??? -> B`로 관대하게 그려버려, 의도적 오류 폴백(`CachedAsset::Fallback`) 경로가 트리거되지 않는 실질적 파서 갭이 있습니다.
      2. 정상 다이어그램에서도 노드 외곽선 파란 톤이 강하고 시퀀스 다이어그램 화살표 라벨이 2줄로 꺾이며(`즉시 버퍼 반영 (<` / `16ms)`), 카드가 콘텐츠 폭이 아닌 전체 폭(`Length::Fill`)으로 확장됩니다.
11. **Antigravity Carousel (`REF-04`):**
    - **Antigravity:** 외곽 카드 테두리나 `CAROUSEL` 라벨 없이 상단 좌측 `Previous` 알약 버튼 · 중앙 캡슐+도트 인디케이터(`▬ • •`) · 우측 `Next` 알약 버튼만 두고, 바로 아래 보더리스 본문을 렌더링합니다.
    - **현재 Penna:** `CAROUSEL` 제목이 포함된 전체 라운드 카드 박스 + `<  1 / 3  >` 텍스트 카운터 형태입니다.
12. **각주 (`REF-04`):**
    - **Antigravity:** 번호 매김 목록(`1. 각주 테스트: ...`)과 본문 인라인 위치로 돌아가는 복귀 화살표(`↩`)를 제공합니다.
    - **현재 Penna:** `[^1]` 라벨 아래 문단을 출력하며 복귀 화살표가 없습니다.

---

## 4. Penna vs. Antigravity 시각 갭 매트릭스 및 개선 백로그

| 우선순위 | 대상 영역 | 현재 Penna 상태 | Antigravity 목표 기준 (`DESIGN-01`) | 대상 크레이트 |
| :--- | :--- | :--- | :--- | :--- |
| **P0** | Mermaid 오류 폴백 | `flowchart INVALID_SYNTAX`가 그래프(`A -> ??? -> B`)로 통과 렌더링됨 | 미지원 헤더/문법 사전 검증으로 `Fallback` 유도 + 상단 경고 배너·하단 원문 코드 2단 출력 | `penna-render`, `penna-app` |
| **P0** | GitHub Alerts (Dark) & Frontmatter · Display Math | Dark 모드에서도 Alerts/Frontmatter/수식에 카드 박스·보더·라벨 적용 | Dark Alert 배경 틴트 제거(좌측 3px 바만 유지), Frontmatter 2열 보더리스, 블록 수식 무테두리 중앙 배치 | `penna-app` |
| **P0** | `H1`/`H2` 자동 밑줄 제거 | `H1`/`H2`마다 `rule::horizontal(1)` 자동 삽입 | 자동 밑줄 제거, 명시적 `---` (`ThematicBreak`)만 수평선 렌더링 | `penna-app` |
| **P1** | 작업 목록 완료 상태 & 모양 | 사각형 체크박스, 완료 항목도 밝은 텍스트 유지 | 원형 체크박스(또는 체크 심볼) + 체크 완료 항목 전체 텍스트·인라인 코드 뮤트 감쇠 | `penna-app` |
| **P1** | Mermaid 카드 폭 · 시퀀스 라벨 · 팔레트 | `Length::Fill` 카드, 파란 노드 보더, 시퀀스 라벨 2줄 꺾임 | 콘텐츠 맞춤(`Shrink`) 차콜 카드, 모노크롬 노드/화살표, 시퀀스 라벨 단일행 유지 | `penna-render`, `penna-app` |
| **P1** | GFM 표 & 코드 블록 크롬 | 표 수직 열선 없음(줄무늬 있음); 코드 헤더 가로선 + `[Copy]` 텍스트 버튼 | 표 내측 수직+수평 그리드선(균일 행 배경); 코드 헤더 선 제거 + 미니멀 복사 아이콘 + 고대비 팔레트 | `penna-app`, `penna-render` |
| **P1** | Carousel & 각주 UX | 외곽 카드 + `CAROUSEL` + `< 1 / 3 >`; `[^1]` 각주 | 보더리스 `Previous` · `▬ • •` · `Next` 바; 윗첨자 각주 참조 + `1. ... ↩` 복귀 링크 | `penna-app`, `penna-core` |
| **P2** | 인라인 수식 실조판 & 코드 알약 톤 | `MathInline`을 모노스페이스 pill로 대체; 코드 pill에 1px 테두리 | 인라인 LaTeX를 SVG/이탤릭 수식으로 인라인 조판; 코드 pill 테두리 제거 + 슬레이트 블루 톤(`#93B4E8` / `#181C24`) | `penna-render`, `penna-app` |

> [!TIP]
> 위 백로그 항목을 구현할 때는 매 수정마다 `.\scripts\cargo-msvc.cmd verify`와 `.\scripts\cargo-msvc.cmd ui-capture`를 함께 실행해 `target\ui-captures\` 출력물을 [`references/antigravity/kitchen-sink/`](references/antigravity/kitchen-sink/)의 `REF-01`–`REF-04`와 직접 나란히 비교 검증합니다.
