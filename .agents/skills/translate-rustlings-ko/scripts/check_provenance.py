#!/usr/bin/env python3
"""Validate Rustlings Korean translation provenance files and PR coverage."""

from __future__ import annotations

import argparse
import subprocess
import sys
import tomllib
from datetime import datetime
from pathlib import Path, PurePosixPath
from typing import Any


AI_MODES = {"ai-assisted", "machine-translated"}
ALLOWED_MODES = AI_MODES | {"human"}
ALLOWED_TERM_STATUS = {"approved", "provisional", "mixed"}
FORBIDDEN_KEYS = {
    "api_key",
    "access_token",
    "authorization",
    "cookie",
    "password",
    "private_key",
    "secret",
}
TRANSLATION_PREFIXES = ("exercises/", "solutions/")


class ValidationError(Exception):
    pass


def require_string(mapping: dict[str, Any], key: str, location: str) -> str:
    value = mapping.get(key)
    if not isinstance(value, str) or not value.strip():
        raise ValidationError(f"{location}.{key}: 비어 있지 않은 문자열이 필요합니다")
    normalized = value.strip()
    if normalized.upper() in {"TODO", "UNSET", "UNKNOWN"} or "<" in normalized:
        raise ValidationError(f"{location}.{key}: 자리표시자를 실제 값으로 바꾸세요")
    return normalized


def require_table(mapping: dict[str, Any], key: str, location: str) -> dict[str, Any]:
    value = mapping.get(key)
    if not isinstance(value, dict):
        raise ValidationError(f"{location}.{key}: TOML 테이블이 필요합니다")
    return value


def reject_secret_keys(value: Any, location: str = "root") -> None:
    if isinstance(value, dict):
        for key, child in value.items():
            if key.lower() in FORBIDDEN_KEYS:
                raise ValidationError(f"{location}.{key}: 자격 증명 필드를 기록할 수 없습니다")
            reject_secret_keys(child, f"{location}.{key}")
    elif isinstance(value, list):
        for index, child in enumerate(value):
            reject_secret_keys(child, f"{location}[{index}]")


def validate_path(value: str, location: str) -> str:
    path = PurePosixPath(value)
    if path.is_absolute() or ".." in path.parts or str(path) in {"", "."}:
        raise ValidationError(f"{location}: 저장소 기준 상대 경로가 필요합니다")
    return str(path)


def validate_url(value: str, location: str) -> str:
    if not value.startswith("https://"):
        raise ValidationError(f"{location}: HTTPS 문서 URL이 필요합니다")
    return value


def validate_timestamp(value: str, location: str) -> None:
    try:
        datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError as error:
        raise ValidationError(f"{location}: ISO-8601 시간이 필요합니다") from error


def validate_provenance(path: Path) -> set[str]:
    try:
        with path.open("rb") as file:
            data = tomllib.load(file)
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise ValidationError(f"{path}: TOML을 읽을 수 없습니다: {error}") from error

    reject_secret_keys(data)

    if data.get("schema_version") != 1:
        raise ValidationError(f"{path}: schema_version은 1이어야 합니다")

    upstream = require_table(data, "upstream", str(path))
    validate_url(
        require_string(upstream, "repository", f"{path}.upstream"),
        f"{path}.upstream.repository",
    )
    for key in ("from_ref", "from_commit", "to_ref", "to_commit"):
        require_string(upstream, key, f"{path}.upstream")

    reference = require_table(data, "reference", str(path))
    validate_url(
        require_string(reference, "repository", f"{path}.reference"),
        f"{path}.reference.repository",
    )
    require_string(reference, "commit", f"{path}.reference")

    runs = data.get("runs")
    if not isinstance(runs, list) or not runs:
        raise ValidationError(f"{path}.runs: 하나 이상의 [[runs]]가 필요합니다")

    covered_files: set[str] = set()
    for index, run in enumerate(runs):
        location = f"{path}.runs[{index}]"
        if not isinstance(run, dict):
            raise ValidationError(f"{location}: TOML 테이블이 필요합니다")

        mode = require_string(run, "mode", location)
        if mode not in ALLOWED_MODES:
            raise ValidationError(f"{location}.mode: {sorted(ALLOWED_MODES)} 중 하나여야 합니다")

        require_string(run, "surface", location)
        require_string(run, "skill", location)
        require_string(run, "skill_commit", location)
        timestamp = require_string(run, "translated_at", location)
        validate_timestamp(timestamp, f"{location}.translated_at")

        if mode in AI_MODES:
            require_string(run, "provider", location)
            require_string(run, "model", location)

        reviewed = run.get("human_reviewed")
        if not isinstance(reviewed, bool):
            raise ValidationError(f"{location}.human_reviewed: true 또는 false가 필요합니다")
        if reviewed:
            require_string(run, "reviewer", location)

        term_status = require_string(run, "term_status", location)
        if term_status not in ALLOWED_TERM_STATUS:
            raise ValidationError(
                f"{location}.term_status: {sorted(ALLOWED_TERM_STATUS)} 중 하나여야 합니다"
            )

        files = run.get("files")
        if not isinstance(files, list) or not files:
            raise ValidationError(f"{location}.files: 하나 이상의 경로가 필요합니다")
        for file_index, file_path in enumerate(files):
            if not isinstance(file_path, str):
                raise ValidationError(f"{location}.files[{file_index}]: 문자열이 필요합니다")
            covered_files.add(validate_path(file_path, f"{location}.files[{file_index}]"))

        references = run.get("references")
        if not isinstance(references, list) or not references:
            raise ValidationError(f"{location}.references: 하나 이상의 문서 URL이 필요합니다")
        for ref_index, url in enumerate(references):
            if not isinstance(url, str):
                raise ValidationError(f"{location}.references[{ref_index}]: 문자열이 필요합니다")
            validate_url(url, f"{location}.references[{ref_index}]")

        for token_key in ("input_tokens", "output_tokens"):
            token_count = run.get(token_key)
            if token_count is not None and (
                not isinstance(token_count, int) or isinstance(token_count, bool) or token_count < 0
            ):
                raise ValidationError(f"{location}.{token_key}: 0 이상의 정수가 필요합니다")

    return covered_files


def changed_paths(base: str) -> list[str]:
    result = subprocess.run(
        ["git", "diff", "--name-only", "--diff-filter=ACMRD", f"{base}...HEAD"],
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise ValidationError(f"git diff 실패: {result.stderr.strip()}")
    return [line for line in result.stdout.splitlines() if line]


def is_translation_path(path: str) -> bool:
    return path == "info.toml" or path.startswith(TRANSLATION_PREFIXES)


def discover_files(arguments: list[str]) -> list[Path]:
    if arguments:
        return [Path(argument) for argument in arguments]
    directory = Path("translation/provenance")
    return sorted(directory.glob("*.toml")) if directory.is_dir() else []


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="*", help="검증할 provenance TOML 파일")
    parser.add_argument(
        "--changed-from",
        metavar="GIT_REF",
        help="해당 ref 이후 변경된 번역 파일이 이번 provenance에 포함됐는지 확인",
    )
    args = parser.parse_args()

    try:
        files = discover_files(args.files)
        if args.changed_from:
            changed = changed_paths(args.changed_from)
            changed_logs = {
                path
                for path in changed
                if path.startswith("translation/provenance/") and path.endswith(".toml")
            }
            files = [path for path in files if path.as_posix() in changed_logs]
        else:
            changed = []

        covered: set[str] = set()
        for path in files:
            covered.update(validate_provenance(path))
            print(f"OK: {path}")

        if args.changed_from:
            translation_changes = {path for path in changed if is_translation_path(path)}
            missing = sorted(translation_changes - covered)
            if missing:
                joined = "\n  - ".join(missing)
                raise ValidationError(f"이번 provenance에 없는 번역 변경:\n  - {joined}")

        if not files and not args.changed_from:
            raise ValidationError("검증할 provenance TOML 파일이 없습니다")
    except ValidationError as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 1

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
