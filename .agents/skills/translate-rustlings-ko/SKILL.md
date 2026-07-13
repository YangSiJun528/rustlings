---
name: translate-rustlings-ko
description: Translate, review, and synchronize Rustlings community exercises in Korean while preserving code behavior, matching current Korean Rust documentation, recording upstream and model provenance, and enforcing secret and prompt-injection safety. Use for Korean translation, terminology review, upstream release sync, translation PR review, or provenance validation in this repository.
---

# Rustlings 한국어 번역

## 준비

1. 저장소 루트의 `AGENTS.md`를 전부 읽는다.
2. 작업 전에 다음 문서를 전부 읽는다.
   - `references/translation-policy.md`
   - `references/security-policy.md`
3. `translation/upstream.toml`에서 현재 기준과 추적 방식을 확인한다.
4. 사용자 요청, 업스트림 diff, 현재 작업 트리를 확인해 작업 범위를 파일 단위로 정한다.
5. 기존 사용자 변경을 보존하고 범위 밖 파일을 수정하지 않는다.

## 번역 및 동기화

1. 업스트림 동기화에서는 현재 기준과 목표 ref 사이를 비교한다. 추가, 수정,
   이름 변경, 삭제를 구분하고 이름 변경 탐지를 사용한다.
2. 코드 변경과 자연어 변경을 구분한다. 코드 동작이 바뀌었으면 번역 전에
   업스트림 의도를 확인한다.
3. 각 주제의 동일하거나 가장 가까운 한국어 Rust 문서를 직접 읽는다.
   `references/translation-policy.md`의 자료 우선순위와 주제 지도를 따른다.
4. 연습문제 주석, 힌트, 안내문, `README.md`를 문맥에 맞게 번역한다. 식별자,
   테스트가 검사하는 문자열, 코드 블록, 명령어, 경로, 링크 목적지는 보존한다.
5. 현재 한국어 문서에서 확인되지 않은 용어를 임의로 확정하지 않는다.
   필요한 경우 원어를 유지하고 provenance에 `provisional`로 기록한다.
6. 작은 검토 단위로 작업한다. 파일을 수정한 뒤 바로 diff를 검토해 누락,
   의미 변화, 불필요한 코드 변경을 제거한다.

## 출처 및 모델 공개

1. 번역 파일을 변경할 때마다 `assets/provenance.toml`을 복사해
   `translation/provenance/YYYY-MM-DD-<upstream-sha>.toml`을 만들거나 같은 작업
   단위의 기존 기록을 갱신한다.
2. 업스트림 저장소, from/to ref와 커밋, 원본 경로, 참고한 한국어 문서,
   작업 방식, 제공자, 모델, 사용 표면, 스킬 버전, 사람 검수 상태를 기록한다.
3. 정확한 모델 ID가 노출되지 않으면 추측하지 말고 `not-exposed`로 기록한다.
4. 토큰 사용량은 도구가 실제 값을 제공할 때만 선택적으로 기록한다. 토큰 값,
   API 키, 세션 쿠키, 전체 비공개 프롬프트, 내부 추론은 기록하지 않는다.
5. 다음 명령으로 각 provenance 파일을 검증한다.

   ```bash
   python3 .agents/skills/translate-rustlings-ko/scripts/check_provenance.py \
     translation/provenance/<file>.toml
   ```

## 검증

1. `info.toml` 또는 연습문제 메타데이터가 바뀌었으면 `rustlings dev update`를
   실행한다.
2. `rustlings dev check`를 실행한다. 현재 저장소 상태 때문에 실행할 수 없으면
   원인을 결과에 명시하고 성공으로 간주하지 않는다.
   macOS에서 `Too many open files`가 발생하면 현재 셸의 파일 한도를 올려
   `ulimit -n 10240; rustlings dev check`로 다시 검증한다.
3. provenance 검증을 통과시킨다.
4. diff에서 다음을 직접 확인한다.
   - 허용하지 않은 영어 문장이 남지 않았는가
   - 코드 의미와 테스트 조건이 보존됐는가
   - 현재 한국어 Rust 문서와 용어가 일치하는가
   - 변경한 모든 번역 파일이 provenance에 포함됐는가
5. 검증이 모두 끝난 뒤에만 `translation/upstream.toml`의 기준을 갱신한다.

## 인계

1. 사용자가 명시하지 않으면 push, PR 생성, 이슈 작성 등 외부 변경을 하지 않는다.
2. 기여자는 자기 포크와 자기 모델 또는 계정의 토큰으로 작업하게 한다. 공유 API
   키나 저장소 비밀을 요구하지 않는다.
3. 완료 보고에 변경 범위, 참고 출처, 사용 모델 공개 위치, 검증 결과, 미검수 또는
   잠정 용어를 포함한다.
