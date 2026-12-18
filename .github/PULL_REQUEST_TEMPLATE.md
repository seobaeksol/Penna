## Summary
- 변경한 내용과 이유를 요약해 주세요.

## Related Issue
- Closes #

## Checklist
- [ ] `.\scripts\cargo-msvc.cmd verify` 통과 (fmt, Clippy `-D warnings`, tests, docs, `TECH-02` 경계)
- [ ] UI 변경 시 `.\scripts\cargo-msvc.cmd ui-capture` 스냅샷 확인 완료
- [ ] 사용자에게 드러나는 변경 사항을 `CHANGELOG.md` (`[Unreleased]`)에 반영
- [ ] WebView / Electron / Node.js / 외부 런타임 의존성을 추가하지 않음
