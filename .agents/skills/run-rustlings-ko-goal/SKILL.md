---
name: run-rustlings-ko-goal
description: Repeatedly run a bounded Rustlings Korean translation or stable-release sync until its translation, provenance, security, and repository checks pass. Use only when the user explicitly requests a goal, persistence, or completion of a defined batch.
---

# Rustlings 한국어 Goal

1. 루트 `AGENTS.md`와 `../translate-rustlings-ko/SKILL.md`를 읽는다.
2. 활성 goal이 있으면 목적이 같은지 확인한다. 다른 활성 goal을 임의로 바꾸지 않는다.
3. 범위와 다음 완료 조건을 포함한 goal을 만든다.
   - 지정 파일 또는 릴리스 차이를 모두 처리함
   - 현재 한국어 Rust 문서와 대조함
   - 코드와 테스트 의미를 보존함
   - 변경 파일의 provenance가 유효함
   - 필수 저장소 검증이 통과함
4. diff와 실패 결과를 감사하고 가장 작은 다음 작업을 번역·검증한다. 안전하게
   진행할 수 있고 조건이 남아 있으면 반복한다.
5. 모든 조건을 증거로 확인한 경우에만 goal을 완료한다. 시간이나 예산 소진은 완료
   조건이 아니다.
6. 필요한 자료, 권한, 테스트 환경 또는 사용자 결정이 없어 진행할 수 없으면
   차단 원인과 재개 조건을 보고한다.

Goal은 로컬 번역과 검증만 허용한다. push, PR, 이슈, 릴리스는 별도 요청 없이는
수행하지 않는다.
