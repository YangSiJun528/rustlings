# 번역 작업하기

## 개요

이 가이드는 연습문제와 관련 문서를 번역하고 변경 출처를 검증하는 절차를 설명한다.

## 시작하기 전에

- [Git](https://git-scm.com/downloads)과 Python 3를 설치한다.
- 저장소 루트에서 작업한다.
- `translation/upstream.toml`의 `local.rustlings_version`과 같은 버전의
  `rustlings` 실행기를 설치한다.
- 번역 범위를 파일 또는 주제 단위로 정한다.

## 번역하기

1. Codex를 사용한다면 저장소의
   [`translate-rustlings-ko`](../.agents/skills/translate-rustlings-ko/SKILL.md)
   스킬과 번역 범위를 지정한다.

   ```text
   $translate-rustlings-ko <파일 또는 주제>
   ```

   이 명령은 번역 규칙, 출처 기록과 검증 절차를 활성화한다.

2. 현재 [한국어 Rust 문서](https://doc.rust-kr.org/)의 같은 주제 문서와
   `translation/upstream.toml`에 기록된 업스트림 원문을 대조한다.

3. `.agents/skills/translate-rustlings-ko/assets/provenance.toml`을 바탕으로
   `translation/provenance/`에 번역 출처 기록(provenance)을 만든다. 원문 참조와
   커밋, 변경 파일, 참고 문서, 작업 방식과 사람 검수 상태를 포함한다.

4. 번역 출처 기록을 검사한다.

   ```bash
   python3 .agents/skills/translate-rustlings-ko/scripts/check_provenance.py \
     translation/provenance/<기록>.toml
   ```

5. `info.toml`이나 연습문제 메타데이터를 변경했다면 생성 파일을 갱신한다.

   ```bash
   rustlings dev update
   ```

6. 저장소를 검증한다.

   ```bash
   rustlings dev check
   ```

## 관련 문서

- [업스트림 변경 반영하기](guide_sync_upstream.md)
