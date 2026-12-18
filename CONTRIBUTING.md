# Contributing to Penna

Penna에 기여해 주셔서 감사합니다! PR을 열기 전에 아래 핵심 규칙과 검증 절차를 확인해 주세요.

## 1. 아키텍처 불변 규칙 (`TECH-02` / `AGENTS.md`)

1. **100% Pure Rust & Zero WebView**: Electron, WebView, Chromium, Node.js, 외부 CLI 런타임 의존성을 추가하지 않습니다.
2. **엄격한 5-크레이트 경계**:
   - `crates/penna-core`: 파일 I/O(`std::fs`, `notify`, `tempfile`), OS 다이얼로그(`rfd`), GUI 크레이트 금지.
   - `crates/penna-editor`: GUI 프레임워크 및 `penna-render`, `penna-fs`, `penna-app` 의존 금지.
   - `crates/penna-render`: GUI 위젯 타입 반환 금지 (순수 RGBA/스타일 스팬만 반환).
   - `crates/penna-fs`: 마크다운 파서(`pulldown-cmark`, `comrak`), GUI 프레임워크 금지.
   - `crates/penna-app`: GUI 셸 전용 (파싱·편집 비즈니스 로직을 UI 셸에 직접 중복 구현하지 않음).
   - 4개 도메인 크레이트는 `#![forbid(unsafe_code)]`를 유지합니다.
3. **프로덕션 코드 패닉 금지**: `unwrap()`, `expect()`, `panic!()`, `dbg!()`, `unimplemented!()`는 Clippy 린트로 금지됩니다.

## 2. 개발 및 검증 방법 (Windows)

```powershell
# 개발 환경 확인
.\scripts\cargo-msvc.cmd check-env

# 코드 포맷
.\scripts\cargo-msvc.cmd fmt --all

# 전체 검증 게이트 (포맷, Clippy -D warnings, 테스트, 문서 빌드, 크레이트 경계 검사)
.\scripts\cargo-msvc.cmd verify

# UI 변경 시 헤드리스 스냅샷(target/ui-captures) 검증
.\scripts\cargo-msvc.cmd ui-capture
```

## 3. 커밋 및 Changelog 규칙

- **Conventional Commits** 형식을 권장합니다 (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`, `test:`).
- 사용자에게 드러나는 기능 추가·버그 수정·성능 개선 PR에는 [CHANGELOG.md](CHANGELOG.md)의 `## [Unreleased]` 섹션에 변경 요약을 함께 기록해 주세요.
- 본인의 변경 사항이 `.\scripts\cargo-msvc.cmd verify`를 통과하는지 확인한 뒤 PR을 제출해 주세요.
