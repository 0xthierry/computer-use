from __future__ import annotations

import re
from pathlib import Path
from typing import Iterable

from quality_metrics.model import (
    RUST_COMPLEXITY,
    RUST_RISKY,
    SCRIPT_COMPLEXITY,
    SCRIPT_RISKY,
    SWIFT_COMPLEXITY,
    SWIFT_RISKY,
    FileMetrics,
)
from quality_metrics.thresholds import apply_thresholds


def iter_source_files(root: Path) -> Iterable[Path]:
    patterns = ["crates/**/*.rs", "helper/**/*.swift", "scripts/**/*.py", "scripts/**/*.sh"]
    seen: set[Path] = set()
    for pattern in patterns:
        for path in root.glob(pattern):
            if path in seen or not path.is_file() or is_excluded(path):
                continue
            seen.add(path)
            yield path


def is_excluded(path: Path) -> bool:
    parts = set(path.parts)
    return "target" in parts or ".git" in parts or ".build" in parts


def analyze_file(path: Path, root: Path) -> FileMetrics:
    text = path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()
    rel_path = path.relative_to(root).as_posix()
    language = language_for(path)
    code_lines = sum(1 for line in lines if is_code_line(line, language))
    metrics = FileMetrics(
        path=rel_path,
        language=language,
        totalLines=len(lines),
        codeLines=code_lines,
        commentBlankLines=len(lines) - code_lines,
        maxFunctionLocEstimate=max_function_length(lines, language),
        complexityScore=complexity_score(text, language),
        riskyMarkers=risky_markers(text, language),
    )
    apply_thresholds(metrics, is_test_file(rel_path, text))
    return metrics


def language_for(path: Path) -> str:
    return {
        ".rs": "rust",
        ".swift": "swift",
        ".py": "python",
        ".sh": "shell",
    }.get(path.suffix, "unknown")


def is_code_line(line: str, language: str) -> bool:
    stripped = line.strip()
    if not stripped:
        return False
    if language in {"rust", "swift"}:
        return not stripped.startswith("//")
    if language in {"python", "shell"}:
        return not stripped.startswith("#")
    return True


def is_test_file(rel_path: str, text: str) -> bool:
    return "/tests/" in rel_path or rel_path.endswith("_test.rs") or "#[cfg(test)]" in text


def max_function_length(lines: list[str], language: str) -> int:
    if language in {"rust", "swift"}:
        return max_brace_function_length(lines, language)
    if language == "python":
        return max_indented_block_length(lines, re.compile(r"^\s*def\s+\w+"))
    if language == "shell":
        return max_shell_function_length(lines)
    return 0


def max_brace_function_length(lines: list[str], language: str) -> int:
    start_re = brace_function_start_re(language)
    max_len = 0
    in_function = False
    start_line = 0
    brace_depth = 0
    seen_open_brace = False

    for index, line in enumerate(lines, start=1):
        if not in_function and start_re.search(line):
            in_function = True
            start_line = index
            brace_depth = 0
            seen_open_brace = False
        if not in_function:
            continue
        brace_depth += line.count("{") - line.count("}")
        seen_open_brace = seen_open_brace or "{" in line
        if seen_open_brace and brace_depth <= 0:
            max_len = max(max_len, index - start_line + 1)
            in_function = False

    if in_function:
        max_len = max(max_len, len(lines) - start_line + 1)
    return max_len


def brace_function_start_re(language: str) -> re.Pattern[str]:
    if language == "rust":
        return re.compile(r"^\s*(pub(\([^)]*\))?\s+)?(async\s+)?(unsafe\s+)?fn\s+\w+")
    return re.compile(r"^\s*(public\s+|private\s+|internal\s+|fileprivate\s+)?(static\s+)?func\s+\w+")


def max_indented_block_length(lines: list[str], start_re: re.Pattern[str]) -> int:
    max_len = 0
    index = 0
    while index < len(lines):
        if not start_re.search(lines[index]):
            index += 1
            continue
        start = index
        indent = len(lines[index]) - len(lines[index].lstrip())
        index += 1
        while index < len(lines):
            stripped = lines[index].strip()
            current_indent = len(lines[index]) - len(lines[index].lstrip())
            if stripped and current_indent <= indent:
                break
            index += 1
        max_len = max(max_len, index - start)
    return max_len


def max_shell_function_length(lines: list[str]) -> int:
    return max_indented_block_length(lines, re.compile(r"^\s*(function\s+\w+|\w+\s*\(\)\s*\{)"))


def complexity_score(text: str, language: str) -> int:
    markers = {
        "rust": RUST_COMPLEXITY,
        "swift": SWIFT_COMPLEXITY,
        "python": SCRIPT_COMPLEXITY,
        "shell": SCRIPT_COMPLEXITY,
    }.get(language, [])
    searchable = strip_strings_and_comments(text, language)
    return sum(len(re.findall(marker, searchable)) for marker in markers)


def strip_strings_and_comments(text: str, language: str) -> str:
    return "\n".join(strip_line(line, language) for line in text.splitlines())


def strip_line(line: str, language: str) -> str:
    comment_marker = "#" if language in {"python", "shell"} else "//"
    result = []
    quote = None
    escaped = False
    index = 0
    while index < len(line):
        char = line[index]
        next_two = line[index : index + 2]
        if quote:
            escaped, quote = update_quoted_state(char, escaped, quote)
            result.append(" ")
        elif next_two == comment_marker or (comment_marker == "#" and char == "#"):
            break
        elif char in {'\"', "'"}:
            quote = char
            result.append(" ")
        else:
            result.append(char)
        index += 1
    return "".join(result)


def update_quoted_state(char: str, escaped: bool, quote: str | None) -> tuple[bool, str | None]:
    if escaped:
        return False, quote
    if char == "\\":
        return True, quote
    if char == quote:
        return False, None
    return False, quote


def risky_markers(text: str, language: str) -> dict[str, int]:
    marker_list = {
        "rust": RUST_RISKY,
        "swift": SWIFT_RISKY,
        "python": SCRIPT_RISKY,
        "shell": SCRIPT_RISKY,
    }.get(language, [])
    markers = {marker: text.count(marker) for marker in marker_list if text.count(marker)}
    if language == "swift":
        count = len(re.findall(r"(?<![=!])!(?!=)", text))
        if count:
            markers["force_unwrap_like_!"] = count
    return markers
