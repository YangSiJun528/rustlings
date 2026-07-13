# Rustlings 한국어 번역

[Rustlings](https://github.com/rust-lang/rustlings) 연습문제의 한국어 번역
저장소다. 실행기는 `cargo install rustlings`로 설치한 공식 버전을 사용한다.

## 원칙

- 안정 릴리스 단위로 동기화한다.
- 현재 [한국어 Rust 문서](https://doc.rust-kr.org/)의 용어를 우선한다.
- 코드와 테스트 의미를 보존한다.
- 변경 출처, 사용 모델과 사람 검수 상태를 provenance에 기록한다.

## 작업

Codex에서는 범위에 따라 다음 스킬을 사용한다.

```text
$translate-rustlings-ko <파일 또는 주제>
$run-rustlings-ko-goal <현재 안정 릴리스>에서 <목표 안정 릴리스>까지 동기화
```

번역 변경에는
`.agents/skills/translate-rustlings-ko/assets/provenance.toml` 형식의 기록을
추가하고 검증한다.

```bash
python3 .agents/skills/translate-rustlings-ko/scripts/check_provenance.py \
  translation/provenance/<기록>.toml
rustlings dev check
```

메타데이터를 변경했다면 `rustlings dev check` 전에 `rustlings dev update`를
실행한다.

## 업스트림 갱신

`main`은 번역 브랜치와 분리해 업스트림을 추적한다.

```bash
git fetch upstream --tags
git branch --force main upstream/main
gh repo sync YangSiJun528/rustlings -b main
```

번역은 `translation/upstream.toml`의 현재 안정 릴리스부터 목표 안정 릴리스까지
필요한 파일만 반영한다.

```bash
CURRENT_REF=v6.5.0
TARGET_REF=v6.6.0
git diff --name-status -M "$CURRENT_REF" "$TARGET_REF" \
  -- exercises solutions info.toml
```

`upstream/main` 전체를 번역 브랜치에 병합하지 않는다. provenance와 저장소 검증이
통과한 뒤에만 `translation/upstream.toml`을 갱신한다.

[Community Exercises 안내](https://rustlings.rust-lang.org/community-exercises/)
