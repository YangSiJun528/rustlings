# Rustlings 한국어 번역

[Rustlings](https://github.com/rust-lang/rustlings) 연습문제를 한국어로 번역하고,
업스트림 릴리스에 맞춰 유지하는 저장소다. Rustlings 실행기는 포크하지 않고
`cargo install rustlings`로 설치한 공식 실행기를 사용한다.

## 원칙

- 같은 주제의 [한국어 Rust 문서](https://doc.rust-kr.org/) 표현을 우선한다.
- 코드 동작과 테스트 의미는 바꾸지 않는다.
- 업스트림 커밋, 참고 문서, 사용 모델, 사람 검수 상태를 공개한다.
- 공유 API 키나 저장소 토큰으로 자동 번역하지 않는다.
- 안정 릴리스 단위로 동기화하고 검증 전에는 기준 커밋을 갱신하지 않는다.

## 기여하기

1. 이 저장소를 자기 계정으로 포크하고 작업 브랜치를 만든다.
2. 자기 모델, 계정 또는 API 토큰으로 로컬에서 작업한다. 자격 증명은 저장소에
   넣지 않는다.
3. Codex에서는 다음 저장소 스킬을 사용한다.

   ```text
   $translate-rustlings-ko <번역하거나 검토할 파일 또는 주제>
   ```

   완료 조건까지 반복하려면 명시적으로 goal 스킬을 호출한다.

   ```text
   $run-rustlings-ko-goal <업스트림 릴리스 또는 번역 범위>
   ```

4. `.agents/skills/translate-rustlings-ko/assets/provenance.toml`을 복사해
   `translation/provenance/`에 작업 기록을 작성한다. 모델 ID를 알 수 없으면
   추측하지 말고 `not-exposed`로 기록한다.
5. 다음 검증을 실행한다.

   ```bash
   python3 .agents/skills/translate-rustlings-ko/scripts/check_provenance.py \
     translation/provenance/<기록>.toml
   rustlings dev check
   ```

6. 번역 변경, provenance, 검증 결과를 함께 PR로 제출한다. 토큰 사용량은 실제
   수치가 제공될 때만 선택적으로 기록하고, 토큰 값이나 비공개 프롬프트는 올리지
   않는다.

다른 AI 도구를 사용할 때도 루트 `AGENTS.md`의 규칙과 같은 provenance 형식을
따른다.

## 개인 유지

PR을 제출하지 않고 개인 포크로 관리해도 된다. `translation/upstream.toml`의
기준부터 원하는 안정 릴리스까지 동기화하고 같은 스킬과 검증 절차를 적용한다.

Rustlings는 번역 저장소를 Community Exercises로 지원한다.
[공식 안내](https://rustlings.rust-lang.org/community-exercises/)
