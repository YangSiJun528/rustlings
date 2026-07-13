---
name: run-rustlings-ko-goal
description: Run a bounded, evidence-driven Codex goal that repeatedly translates, reviews, or synchronizes Korean Rustlings work until every repository translation, provenance, security, and validation condition passes. Use only when the user explicitly asks to activate a goal, keep going, finish a translation batch, or continue until defined conditions are satisfied.
---

# Rustlings 한국어 Goal 실행

## 시작 조건

1. 이 스킬이 명시적으로 호출됐거나 사용자가 goal, 반복 실행, 완료 조건까지의
   지속 작업을 명시한 경우에만 goal을 만든다.
2. 계획, 설명, 단순 검토만 요청받았으면 goal을 만들지 않는다.
3. 루트 `AGENTS.md`와 다음 파일을 전부 읽는다.
   - `../translate-rustlings-ko/SKILL.md`
   - `../translate-rustlings-ko/references/translation-policy.md`
   - `../translate-rustlings-ko/references/security-policy.md`
   - `references/goal-contract.md`
4. `get_goal`을 사용할 수 있으면 활성 goal을 확인한다. 이미 활성 goal이 있으면
   목적이 같은지 확인한다. 다른 목적이면 기존 goal을 임의로 교체하지 말고
   사용자에게 정리를 요청한다.

## Goal 생성

1. `references/goal-contract.md`를 사용해 결과, 검증 표면, 보존 조건, 작업 범위,
   반복 정책, 중단 조건이 있는 목적을 작성한다.
2. `create_goal`을 사용할 수 있으면 목적을 생성하고 즉시 실제 작업을 시작한다.
   사용자가 토큰 예산을 명시한 경우에만 해당 예산을 설정한다.
3. goal 도구가 없으면 동일한 계약을 현재 작업의 체크리스트로 사용하고 자동
   지속을 보장할 수 없음을 알린다.

## 반복 루프

goal이 활성 상태인 동안 다음 순서를 반복한다.

1. 현재 증거를 감사한다: diff, 남은 파일, provenance, 검증 결과를 확인한다.
2. 다음으로 가장 가치 있는 작은 작업 단위를 선택한다.
3. `$translate-rustlings-ko`의 번역·출처·보안 절차를 적용한다.
4. provenance를 기록하고 검증 명령을 실행한다.
5. 실패 원인을 수정한 뒤 완료 조건을 다시 감사한다.
6. 조건이 남았고 안전하게 진행할 수 있으면 다음 반복으로 계속한다.

결과를 확인하지 않은 반복, 같은 실패를 근거 없이 되풀이하는 반복, 도구 호출이나
파일 변화가 없는 반복은 만들지 않는다.

## 완료 및 중단

다음 조건을 모두 증거로 확인한 경우에만 goal을 완료한다.

- 지정된 번역 또는 업스트림 동기화 범위가 모두 처리됨
- 현재 한국어 Rust 문서와 용어·문체가 대조됨
- 코드 동작과 테스트 의미가 보존됨
- 변경한 모든 번역 파일의 provenance가 유효함
- 사용 모델과 검수 상태가 공개됨
- 필수 저장소 검증이 통과함
- 미해결 보안 문제와 미보고 잠정 용어가 없음

조건을 모두 확인한 뒤 `update_goal`을 사용할 수 있으면 `complete`로 표시한다.

예산 소진, 시간 경과, 일부 파일 완료만으로 완료 처리하지 않는다. 권한, 자료,
테스트 환경 또는 사용자 결정이 필요해 더 진행할 수 없으면 시도한 경로, 확보한
증거, 정확한 차단 원인, 재개에 필요한 입력을 보고한다.

## 외부 작업 경계

1. goal은 번역과 로컬 검증 권한만 확장한다. push, PR 생성, 이슈 작성, 릴리스,
   저장소 설정 변경 권한을 포함하지 않는다.
2. 기여자는 자기 포크에서 자기 모델과 자기 토큰으로 실행한다. 자격 증명을
   저장소 파일, 로그, provenance, PR 본문에 기록하지 않는다.
3. 사용자가 PR 생성을 별도로 요청하지 않으면 검증된 로컬 변경과 제출 지침까지만
   제공한다.
