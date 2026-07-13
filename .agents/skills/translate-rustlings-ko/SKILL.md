---
name: translate-rustlings-ko
description: Translate, review, or synchronize Rustlings community exercises in Korean. Use for Korean translation, terminology changes, stable-release sync, translation review, and provenance validation in this repository.
---

# Rustlings 한국어 번역

1. 루트 `AGENTS.md`, `translation/upstream.toml`, 작업 트리를 확인하고 파일
   단위로 범위를 정한다.
2. 업스트림 동기화라면 `git diff --name-status -M <현재-ref> <목표-ref>`로
   안정 릴리스 사이의 추가·수정·이름 변경·삭제를 구분한다.
   `upstream/main` 전체를 번역 브랜치에 병합하지 않는다.
3. 같은 주제의 현재 한국어 Rust 문서를 읽고 주석, 힌트와 `README.md`를
   번역한다. 코드, 식별자, 테스트 문자열, `TODO`와 파일 대응은 보존한다.
4. 파일을 작은 단위로 수정하고 바로 diff를 검토한다. 불확실한 용어는 원어를
   유지하거나 `provisional`로 기록한다.
5. 번역의 원문, 참고 자료와 작업 방식을 추적하기 위해
   `.agents/skills/translate-rustlings-ko/assets/provenance.toml`을 바탕으로
   `translation/provenance/YYYY-MM-DD-<upstream-sha>.toml`을 작성한다.
   변경 파일, 출처, 모델 ID 또는 `not-exposed`, 사람 검수 상태를 기록한다.
6. 다음 명령으로 provenance를 검사하고 저장소를 검증한다. `info.toml`이나
   연습문제 메타데이터가 바뀌었으면 먼저 `rustlings dev update`를 실행한다.

   ```bash
   python3 .agents/skills/translate-rustlings-ko/scripts/check_provenance.py \
     translation/provenance/<기록>.toml
   rustlings dev check
   ```

7. 모든 검증이 통과한 뒤에만 `translation/upstream.toml`을 갱신한다.

외부 push, PR, 이슈와 릴리스는 사용자가 별도로 요청한 경우에만 수행한다.
