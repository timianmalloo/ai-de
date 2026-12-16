#!/usr/bin/env python3
"""Validate MCP stdio discovery output without launching a process."""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any, NoReturn

EXPECTED_TOOLS = [
    "aide_whoami",
    "aide_board_read",
    "aide_board_post",
    "aide_episode_open",
    "aide_episode_close",
]


class IntegrityError(ValueError):
    """The capture is not an accepted MCP discovery observation."""


def fail(message: str) -> NoReturn:
    raise IntegrityError(message)


def reject_constant(value: str) -> NoReturn:
    fail(f"non-JSON numeric constant: {value}")


def unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            fail(f"duplicate JSON member: {key}")
        result[key] = value
    return result


def load_response(line: str, line_number: int) -> dict[str, Any]:
    try:
        value = json.loads(
            line,
            parse_constant=reject_constant,
            object_pairs_hook=unique_object,
        )
    except IntegrityError:
        raise
    except (json.JSONDecodeError, TypeError, ValueError) as exc:
        fail(f"line {line_number} is not valid JSON: {exc}")
    if type(value) is not dict:
        fail(f"line {line_number} is not a JSON object")
    return value


def require_success(response: dict[str, Any], expected_id: int, line_number: int) -> dict[str, Any]:
    if response.get("jsonrpc") != "2.0":
        fail(f"line {line_number} is not JSON-RPC 2.0")
    if type(response.get("id")) is not int or response["id"] != expected_id:
        fail(f"line {line_number} has the wrong integer request id")
    if "error" in response:
        fail(f"line {line_number} is an error response")
    if "method" in response:
        fail(f"line {line_number} is a notification or request")
    result = response.get("result")
    if type(result) is not dict:
        fail(f"line {line_number} has no object result")
    return result


def validate(path: Path) -> None:
    try:
        text = path.read_bytes().decode("utf-8", errors="strict")
    except UnicodeDecodeError as exc:
        fail(f"stdout is not strict UTF-8: {exc}")
    except OSError as exc:
        fail(f"cannot read stdout file: {exc}")

    without_crlf = text.replace("\r\n", "\n")
    if "\r" in without_crlf:
        fail("stdout contains a bare CR instead of an LF line delimiter")
    lines = without_crlf.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    if len(lines) != 2:
        fail(f"expected exactly two stdout lines, got {len(lines)}")

    initialize = require_success(load_response(lines[0], 1), 1, 1)
    tools_list = require_success(load_response(lines[1], 2), 2, 2)

    if initialize.get("protocolVersion") != "2024-11-05":
        fail("initialize protocolVersion is not 2024-11-05")

    tools = tools_list.get("tools")
    if type(tools) is not list:
        fail("tools/list result.tools is not an array")
    names: list[Any] = []
    for index, tool in enumerate(tools):
        if type(tool) is not dict or type(tool.get("name")) is not str:
            fail(f"tools/list entry {index} has no string name")
        names.append(tool["name"])
    if names != EXPECTED_TOOLS:
        fail(f"tools/list names differ: {names!r}")


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(f"usage: {Path(argv[0]).name} STDOUT_FILE", file=sys.stderr)
        return 2
    try:
        validate(Path(argv[1]))
    except IntegrityError as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    print("PASS: MCP discovery capture satisfies the fixture contract")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))