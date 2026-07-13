# 업스트림 변경 반영하기

## 개요

이 가이드는 포크의 `main`을 최신 상태로 유지하고, 새 안정 릴리스의 변경을 한국어
번역에 반영하는 절차를 설명한다.

## 시작하기 전에

- [Git](https://git-scm.com/downloads)과
  [GitHub CLI](https://cli.github.com/)를 설치하고 `gh auth login`으로 인증한다.
- `origin`은 `https://github.com/YangSiJun528/rustlings.git`을 가리켜야 한다.
- 이 문서에서 업스트림은 원본 저장소 `rust-lang/rustlings`를 뜻한다.
- 번역 브랜치에서 작업한다.

## 업스트림 반영하기

1. `upstream` 원격이 없다면 등록하고 원격 구성을 확인한다.

   ```bash
   git remote add upstream https://github.com/rust-lang/rustlings.git
   git remote -v
   ```

   `upstream`이 이미 있으면 `git remote add`는 생략한다.

2. 업스트림 커밋과 태그를 가져온다.

   ```bash
   git fetch upstream --tags
   ```

3. 로컬과 포크의 `main`을 업스트림에 맞춘다.

   ```bash
   git branch --force main upstream/main
   gh repo sync YangSiJun528/rustlings -b main
   ```

4. `translation/upstream.toml`의 `upstream.ref`에서 현재 안정 릴리스를 확인한다.
   [Rustlings 릴리스](https://github.com/rust-lang/rustlings/releases)에서 반영할 새
   안정 릴리스 태그를 목표로 정한다. `main`은 번역 기준으로 사용하지 않는다.

5. 아래 변수 값을 현재 ref와 목표 ref로 바꾸고 연습문제, 솔루션과 메타데이터의
   변경을 확인한다. `-M`은 이름이 바뀐 파일을 탐지한다.

   ```bash
   CURRENT_REF=v6.5.0
   TARGET_REF=v6.6.0
   git diff --name-status -M "$CURRENT_REF" "$TARGET_REF" -- \
     exercises solutions info.toml
   ```

6. Codex를 사용한다면 저장소의
   [`run-rustlings-ko-goal`](../.agents/skills/run-rustlings-ko-goal/SKILL.md)
   스킬에 동기화 범위를 지정한다.

   ```text
   $run-rustlings-ko-goal <현재 안정 릴리스>에서 <목표 안정 릴리스>까지 동기화
   ```

   이 명령은 지정한 릴리스 차이를 번역하고 검증이 통과할 때까지 반복한다.

7. [번역 작업하기](guide_translate.md)에 따라 변경 파일의 번역 출처 기록을 만들고
   저장소를 검증한다.

8. 모든 검증이 통과한 뒤 `translation/upstream.toml`의 `upstream.ref`,
   `upstream.commit`, `local.rustlings_version`, `local.recorded_on`을 목표
   릴리스 기준으로 갱신한다.

`upstream/main` 전체를 번역 브랜치에 병합하지 않는다.
