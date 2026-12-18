# 구현 로드맵 및 착수 가이드 (Implementation Roadmap)

| 항목 | 내용 |
| :--- | :--- |
| **문서 ID** | `TECH-03` |
| **버전** | `v1.0` |
| **작성일** | `2026-12-17` (갱신: `2026-12-18`) |
| **상태** | `v1.0.0 Implemented` |

---

## 1. 전체 마일스톤 로드맵

```mermaid
flowchart LR
    P0["Phase 0 (1주) - 기술 스파이크 및 워크스페이스 부트스트랩"] --> Gate{"Go / No-Go 게이트"}
    Gate -->|"GPUI 통과"| P1["Phase 1 (2~3주) - Core IR 및 Reader Mode (v0.1)"]
    Gate -->|"IME 이슈 시 Iced 전환"| P1
    P1 --> P2["Phase 2 (2~3주) - Split Mode 에디터 및 편집 UX (v0.2)"]
    P2 --> P3["Phase 3 (3~4주) - 워크스페이스 / Live / 내보내기 (v1.0)"]
    P3 --> P4["Phase 4 (지속) - macOS·Linux 및 인라인 코멘트 (v1.5+)"]
```

| 단계 | 예상 기간 | 목표 버전 | 핵심 산출물 |
| :--- | :--- | :--- | :--- |
| **Phase 0** | 1주 | `Bootstrap` | Cargo Workspace 골격, GPUI Windows/한글 IME 스파이크, 순수 Rust Mermaid/LaTeX SVG PoC |
| **Phase 1** | 2~3주 | `v0.1-alpha` | `penna-core` 전체 IR, Reader Mode 뷰어, 코드/수식/다이어그램/Carousel/Alerts, TOC, 테마, 외부 변경 자동 리로드 |
| **Phase 2** | 2~3주 | `v0.2-mvp` | `penna-editor` (`ropey` + Undo/Redo), Split Mode, 양방향 스크롤 동기화, 툴바·슬래시 명령·이미지 붙여넣기, 원자적 저장, 검색/치환 |
| **Phase 3** | 3~4주 | `v1.0` | 폴더 워크스페이스 트리, 멀티 탭, `Ctrl+P` Quick Open, Live Hybrid Mode, 표 편집 헬퍼, HTML/PDF 내보내기, Windows `.exe` 인스톨러 |
| **Phase 4** | 지속 | `v1.5+` | macOS/Linux 패키징, `tree-sitter` 옵션, 커스텀 테마 프리셋, Antigravity 스타일 문서 내 인라인 코멘트 |

---

## 2. Phase별 상세 작업 체크리스트 및 완료 기준 (DoD)

### Phase 0: 기술 스파이크 & 워크스페이스 부트스트랩 (1주)
> [!IMPORTANT]
> 본격적인 기능 개발 전에 **Windows 환경에서의 GPUI 한글 IME**와 **순수 Rust 수식/다이어그램 렌더링 품질**을 반드시 먼저 검증합니다.

- [x] 루트 `Cargo.toml` 및 5개 크레이트(`penna-core`, `penna-editor`, `penna-render`, `penna-fs`, `penna-app`) 스캐폴딩
- [x] **Spike A (GPUI Windows):** Win32 창 띄우기, DirectWrite 기반 한글+영문+고정폭 폰트 렌더링 확인, **한글 2벌식 IME 조합(`ㄱ`→`가`→`각`) 입력 및 커서 위치 검증**
- [x] **Spike B (Pure Rust Rich Render):** `mermaid-rs-renderer` + `latex-rust` + `resvg`/`tiny-skia`로 샘플 플로우차트와 이차방정식 근의 공식 PNG/RGBA 출력 테스트
- [x] **Go / No-Go 판정:** Spike A에서 GPUI Windows IME 버그가 3일 내 우회 불가능한 수준이면 `ADR-01` 폴백 전략에 따라 `penna-app` 백엔드를 `Iced`로 결정 (`iced 0.14.0` 채택 완료)
- **완료 기준 (DoD):** 테스트 창에서 한글 입력과 샘플 Mermaid/LaTeX 이미지가 크래시 없이 렌더링되고, 콜드 스타트 `< 150ms` 확인.

### Phase 1: 핵심 파서 & Reader Mode MVP (`v0.1-alpha`, 2~3주)
- [x] `penna-core`: `pulldown-cmark` 기반 `DocumentIr` 파서 구현 (GFM 전체 + YAML Frontmatter + GitHub Alerts 5종 + `carousel` 블록 + TOC 추출)
- [x] `penna-core`: `toggle_checkbox()` 외과적 바이트 치환 함수 및 단위 테스트
- [x] `penna-render`: `syntect` 하이라이터 + `Mermaid`/`LaTeX`/이미지 비동기 워커 풀 + `128MB` LRU 캐시
- [x] `penna-fs`: `notify` 외부 파일 변경 감지 및 자기 저장 무시 해시 필터
- [x] `penna-app`: Reader Mode UI (라이트/다크 테마, TOC 사이드 패널, 코드 복사 버튼, Carousel 슬라이드 전환, 이미지 라이트박스, CLI `penna <file.md>` 실행)
- **완료 기준 (DoD):** 현재 작성된 `Penna` PRD/Tech 문서 7개 자체가 골든 테스트 픽스처로 깨짐 없이 렌더링되며, 10,000줄 테스트 문서 스크롤 시 `>= 60 FPS` 유지.

### Phase 2: Split Mode 에디터 & 쾌적한 편집 UX (`v0.2-mvp`, 2~3주)
- [x] `penna-editor`: `ropey` 기반 텍스트 버퍼, 선택 영역, 단어/시간 단위 Undo/Redo 트랜잭션
- [x] `penna-editor`: 스마트 리스트/인용구 자동 이어쓰기, `Tab`/`Shift+Tab` 들여쓰기, `Ctrl+B`/`I`/`K` 인라인 토글
- [x] `penna-app`: 좌/우 Split View + 드래그 비율 조절 + 양방향 스크롤 동기화
- [x] `penna-app`: 상단 서식 툴바, `/` 슬래시 명령 팝오버, 클립보드/드래그&드롭 이미지 `./assets/` 자동 저장
- [x] `penna-app`: `Ctrl+S` 원자적 저장, 외부 변경 충돌 해결 배너, 문서 내 검색/치환(`Ctrl+F`/`Ctrl+H`)
- **완료 기준 (DoD):** 일반 사용자가 마크다운 문법을 직접 치지 않고도 툴바·슬래시 명령·이미지 붙여넣기만으로 제목, 표, Alert, 수식, 다이어그램이 포함된 문서를 작성·저장할 수 있음.

### Phase 3: 워크스페이스 · Live Hybrid Mode · 내보내기 (`v1.0`, 3~4주)
- [x] 폴더 워크스페이스 트리 사이드바 + 멀티 탭 + `Ctrl+P` Quick Open
- [x] Live Hybrid Mode (커서 진입 블록 인라인 소스 편집 ↔ 포커스 이탈 시 즉시 렌더링)
- [x] 마크다운 표(Table) 간편 편집 미니 컨트롤 (행/열 추가·삭제, 자동 정렬)
- [x] 단일 HTML 내보내기 + 순수 Rust PDF 내보내기
- [x] Windows 단일 `.exe` 릴리스 빌드 최적화(`< 25MB`), 인스톨러(`packaging/windows/penna.iss`) 및 `.md` 파일 연결 등록(`register-md-assoc.ps1`)
- **완료 기준 (DoD):** KPI 목표(콜드 스타트 `< 150ms`, 유휴 메모리 `< 50MB`, 바이너리 `< 25MB`, 입력 지연 `< 16ms`) 전 항목 통과 및 클린 Windows PC 설치/실행 검증 완료.

---

## 3. 기술 리스크 및 완화 전략 매트릭스

| ID | 리스크 항목 | 발생 가능성 | 영향도 | 완화 및 대응 전략 |
| :--- | :--- | :---: | :---: | :--- |
| **R1** | **Windows 한글 IME 조합 버그 (GPUI)** | 중 | **상** | Phase 0 최우선 1주차 스파이크로 검증. 블로커 발생 시 `penna-core` 수정 없이 `penna-app`만 `Iced`로 즉시 전환. |
| **R2** | **순수 Rust Mermaid/LaTeX 문법 커버리지 한계** | 상 | 중 | 지원 다이어그램/수식 범위를 명확히 문서화하고, 미지원 구문 시 앱 패닉 없이 원문 코드 + 경고 배지로 안전 폴백. |
| **R3** | **대형 문서(10,000+ 줄) 렌더링 프레임 드롭** | 중 | 상 | 블록 단위 가상 스크롤 + 50~80ms 디바운스 파싱 + 비동기 워커 풀 래스터라이징으로 UI 스레드 블로킹 원천 차단. |
| **R4** | **순수 Rust PDF 내보내기 레이아웃 품질 저하** | 중 | 중 | MVP(`v0.1~v0.2`)에서 분리해 `v1.0`에 배치하고, HTML 출력과 함께 `krilla` 벡터/폰트 임베딩 품질 집중 검증. |
| **R5** | **OS별 CJK/수학 폰트 누락 또는 깨짐** | 중 | 중 | Windows 기본 폰트 체인(`Pretendard`/`Malgun Gothic`) 외에 경량 수학 폰트(`STIX Two Math`)를 바이너리 리소스로 내장 검토. |
| **R6** | **GPUI 업스트림 API 급변** | 중 | 중 | `Cargo.lock` 버전 고정(Pinning) 및 5개 크레이트 경계 분리로 업스트림 업데이트 영향을 `penna-app` 한 곳으로 국한. |

---

## 4. 즉시 착수용 워크스페이스 청사진

Phase 0를 시작할 때 루트 `C:\Users\suyou\Projects\penna\Cargo.toml`을 아래 구조로 초기화하는 것을 권장합니다.

```toml
[workspace]
resolver = "2"
members = [
    "crates/penna-core",
    "crates/penna-editor",
    "crates/penna-render",
    "crates/penna-fs",
    "crates/penna-app",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT OR Apache-2.0"
authors = ["Penna Contributors"]

[workspace.dependencies]
pulldown-cmark = "0.13"
ropey = "1.6"
syntect = "5.2"
resvg = "0.45"
usvg = "0.45"
tiny-skia = "0.11"
image = "0.25"
notify = "8.0"
notify-debouncer-mini = "0.5"
tempfile = "3.15"
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
thiserror = "2.0"
anyhow = "1.0"
tracing = "0.1"
```

> [!TIP]
> **1호 골든 테스트 픽스처 추천:** 지금 작성된 `README.md`와 `docs/prd/*.md`, `docs/tech/*.md` 7개 문서는 GFM 표, GitHub Alerts, Mermaid `flowchart`·`sequenceDiagram`·`stateDiagram-v2`, 코드 블록, 수식 예시를 모두 포함하고 있으므로, `tests/fixtures/`의 첫 번째 통합 테스트 문서로 그대로 활용하기 좋습니다!
