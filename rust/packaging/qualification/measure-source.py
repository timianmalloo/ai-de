"""Measure the actual CLI handlers on the AI-DE source corpus without retaining source text."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import subprocess
import tempfile


def check_visit(binary, workspace, directory):
    commands = [
        "understand inspect src",
        "understand edges latest src/AiDe.Core/Sessions",
        "understand graph latest src/AiDe.Core/Sessions",
        "understand inspect src",
        "compare draft " + "x" * 100_000,
        "compare append second line",
        "investigate new 7 Measure editor input",
        "notebook new 7",
        "notebook line " + "x" * 100_000,
        'notebook insert "雪"',
        "notebook save",
        "quit",
    ]
    proc = subprocess.run(
        [str(binary), "--workbench", "--data", str(directory / "notes"), "--entries", str(directory / "entries")],
        cwd=workspace,
        input=("\n".join(commands) + "\n").encode(),
        capture_output=True,
        timeout=60,
        check=True,
    )
    views = proc.stdout.decode("utf-8")
    diagnostic = proc.stderr.decode("utf-8")
    ids = re.findall(r"Snapshot: ([a-f0-9]{64}) ", views)
    if len(ids) != 4 or len(set(ids)) != 1:
        raise ValueError("scope changed or a snapshot was unavailable")
    edges = re.findall(r"^(e\d+ calls csharp TemplateLoader\.Load .* -> AiDe\.Core\.Sessions\.TemplateLoader\.Load .*)$", views, re.M)
    if len(edges) != 4 or len(set(edges)) != 1:
        raise ValueError("graph, list and refresh did not agree on the known-edge control")
    census = re.findall(r"(\d+) parsed / (\d+) captured files, (\d+) bound / (\d+) unbound calls, (\d+) omission", views)
    if len(census) != 4 or len(set(census)) != 1 or views.count("Draft updated.") != 2:
        raise ValueError("producer census or draft acknowledgment missing")
    expected = hashlib.sha256(("x" * 100_000 + "雪").encode()).hexdigest()
    if f"Saved revision 2 for investigation 7 (sha256 {expected})" not in views:
        raise ValueError("the editor did not preserve the exact 100k document and insertion")
    elapsed = re.findall(r'event=tool name="(Understand|Compare|Notebook)" elapsed_us=(\d+) bytes=\d+ handler_returned_ok=true', diagnostic)
    if [item[0] for item in elapsed] != ["Understand"] * 4 + ["Compare"] * 2 + ["Notebook"] * 4:
        raise ValueError("incomplete handler telemetry")
    return ids[0], list(map(int, census[0])), [int(item[1]) / 1000 for item in elapsed]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--workspace", type=Path, default=Path.cwd())
    parser.add_argument("--count", type=int, default=30)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.count <= 0:
        parser.error("positive sample count required")
    binary = args.binary.resolve(strict=True)
    workspace = args.workspace.resolve(strict=True)
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    samples = []
    for _ in range(args.count):
        with tempfile.TemporaryDirectory(prefix="aide-source-") as path:
            samples.append(check_visit(binary, workspace, Path(path)))
    first_id, first_census, _ = samples[0]
    if not all(identifier == first_id and census == first_census for identifier, census, _ in samples):
        raise ValueError("corpus changed across samples")
    if digest != hashlib.sha256(binary.read_bytes()).hexdigest():
        raise ValueError("executable changed")
    stats = {}
    for index, name in enumerate(("initial", "filter", "graph", "recapture", "draft_100k", "append_100k",
                                  "notebook_new", "notebook_line_100k", "notebook_insert_100k",
                                  "notebook_save_100k")):
        timings = sorted(values[index] for _, _, values in samples)
        stats[name] = {f"p{p}": timings[math.ceil(len(timings)*p/100)-1] for p in (50, 95)}
    receipt = {
        "executable_sha256": digest, "count": args.count, "snapshot": first_id,
        "scope": "src", "filter": "src/AiDe.Core/Sessions",
        "census": dict(zip(("parsed", "captured", "bound", "unbound", "omissions"), first_census)),
        "measurement": "Handler elapsed ms, including buffered rendering. Excludes terminal paint, transport and startup.",
        "stats": stats, "samples_ms": [row for _, _, row in samples],
    }
    with args.output.open("x", encoding="utf-8", newline="\n") as file:
        json.dump(receipt, file, indent=2)
    print(json.dumps(stats))


if __name__ == "__main__":
    main()
