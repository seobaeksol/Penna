---
title: "Penna Kitchen Sink Fixture (한국어/English 통합 테스트)"
author: "Penna Contributors"
date: "2026-12-17"
tags: [markdown, gfm, mermaid, latex, carousel, cjk]
---

# Penna Kitchen Sink (H1 제목)

이 문서는 **Penna**의 모든 마크다운 확장 문법과 엣지 케이스를 검증하기 위한 통합 골든 픽스처입니다. 영문(English)과 한글(한국어)이 한 문단 안에 자연스럽게 섞여 있을 때 줄바꿈, *기울임*, ~~취소선~~, `인라인_코드`, 그리고 각주[^1]가 깨지지 않아야 합니다.

## Heading Level 2 (H2)

### Heading Level 3 (H3)

#### Heading Level 4 (H4)

##### Heading Level 5 (H5)

###### Heading Level 6 (H6)

---

## 1. GitHub Alerts (5종 + 대소문자 + 중첩 문단)

> [!NOTE]
> 기본 정보 알림입니다. `penna-core`는 `Range<usize>` 바이트 오프셋을 유지합니다.

> [!TIP]
> 체크박스를 클릭하면 문서 전체를 재직렬화하지 않고 3바이트만 치환합니다.

> [!IMPORTANT]
> 순수 Rust 파이프라인(`pulldown-cmark` + `resvg` + `tiny-skia`)만 사용합니다.
>
> 두 번째 문단과 리스트도 카드 내부에 정상 중첩되어야 합니다:
> - 첫 번째 중첩 항목
> - 두 번째 중첩 항목

> [!WARNING]
> 외부 파일이 변경되었는데 미저장 편집 내용이 있으면 충돌 해결 배너를 띄웁니다.

> [!CAUTION]
> UI 스레드에서 무거운 동기 래스터화를 수행하면 프레임 드롭이 발생합니다.

> [!note]
> 소문자 마커(`[!note]`)도 대소문자 구분 없이 정상 승격되어야 합니다.

---

## 2. GFM 표 및 정렬 (Tables)

| 크레이트 | 역할 (가운데 정렬) | 목표 지연 시간 |
| :--- | :---: | ---: |
| `penna-core` | IR 파싱 & 외과적 편집 | `< 5 ms` |
| `penna-editor` | `ropey` 버퍼 & Undo/Redo | `< 16 ms` |
| `penna-render` | **비동기** SVG/RGBA 캐시 히트 | `< 2 ms` |

---

## 3. 작업 목록 및 중첩 인용구 (Task Lists & Blockquotes)

- [ ] Phase 0: Windows GPUI 한글 IME 스파이크 검증
  - [x] `rustc 1.98.1` 도구체인 고정
  - [ ] `ㄱ` -> `가` -> `각` 조합 중 Preedit 밑줄 확인
- [x] 워크스페이스 5-크레이트 경계 분리

> 바깥쪽 인용구입니다.
>
> > 중첩된 안쪽 인용구와 **강조 텍스트**입니다.

---

## 4. 코드 블록 (Syntax Highlighting)

```rust
use std::ops::Range;

pub fn toggle_checkbox(source: &mut String, span: Range<usize>) -> bool {
    matches!(source.get(span), Some("[ ]") | Some("[x]"))
}
```

```toml
[package]
name = "penna-core"
edition = "2024"
```

```powershell
cargo xtask verify --quick
```

---

## 5. LaTeX 수식 및 통화 오탐 방지 (Math & Currency Guards)

인라인 수식 테스트: 질량-에너지 등가성은 $E = mc^2$ 이며, 피타고라스 정리는 \(a^2 + b^2 = c^2\) 로 표기합니다.

통화 기호 오탐 방지 테스트: 이 노트의 가격은 $100 이거나 \$50 할인된 $ 200 수준이며 수식으로 오인되지 않아야 합니다.

블록 수식 테스트 (이차방정식 근의 공식):

$$
x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
$$

대괄호 블록 수식:

\[
\int_{0}^{\infty} e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}
\]

---

## 6. Mermaid 다이어그램 및 안전 폴백

```mermaid
flowchart LR
    File["Markdown File"] --> Parser["penna-core IR"]
    Parser --> Render["penna-render SVG"]
    Render --> Cache["128MB LRU Cache"]
```

```mermaid
sequenceDiagram
    participant U as 사용자
    participant E as penna-editor
    participant R as penna-render
    U->>E: 한글 입력 (가나다)
    E-->>U: 즉시 버퍼 반영 (< 16ms)
    E->>R: 디바운스 IR 스냅샷 (<= 80ms)
```

```mermaid
stateDiagram-v2
    [*] --> ReaderMode
    ReaderMode --> SplitMode : Ctrl+E
    SplitMode --> ReaderMode : Ctrl+E
```

의도적 문법 오류 폴백 테스트 (앱이 패닉 없이 원문 코드 + 경고 배지로 폴백해야 함):

```mermaid
flowchart INVALID_SYNTAX
    A ---> ??? ---> B
```

---

## 7. Antigravity Carousel 블록

````carousel
### 슬라이드 1: 텍스트 & 알림

Reader Mode에서는 깔끔한 문서 열람에 집중합니다.

<!-- slide -->

### 슬라이드 2: 코드 예시

```rust
fn main() {
    println!("Hello, Penna Carousel!");
}
```

<!-- slide -->

### 슬라이드 3: 비교 표

| 모드 | 용도 |
| :--- | :--- |
| Reader | 읽기 & 체크박스 토글 |
| Split | 소스 편집 & 실시간 프리뷰 |
````

---

[^1]: 각주 테스트: `pulldown-cmark`의 GFM Footnotes 확장으로 파싱됩니다.
