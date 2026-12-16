"""Reconcile pinned W0 source and historical producer receipts against local Git.

Run from a checkout with the original commit history. This never executes code
from a historical revision and never modifies the audit. It verifies the
producer record, not test coverage or acceptance of the original goal.
"""
import json
import re
import subprocess
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LOG = "docs/audit/audit-log.jsonl"
PINS = ROOT / "docs/proof/cli-reference-readback.json"
COUNTS = re.compile(
    r"Passed!\s+- Failed:\s*(\d+), Passed:\s*(\d+), Skipped:\s*(\d+), "
    r"Total:\s*(\d+), Duration: .+ - AiDe\.(App|Core)\.Tests\.dll \(net10\.0\)"
)


def git(*args):
    return subprocess.run(
        ["git", "--no-replace-objects", *args], check=True, cwd=ROOT, stdout=subprocess.PIPE
    ).stdout


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


@lru_cache(maxsize=4)
def entries(ref):
    # Compare the original JSON bytes as well as the object identity.
    raw = git("cat-file", "blob", f"{ref}:{LOG}").splitlines()
    rows = [(json.loads(line)["id"], line) for line in raw if line.strip()]
    require(len(dict(rows)) == len(rows), "duplicate audit id")
    return dict(rows)


def check(pin):
    key = pin["id"]
    intro, change = pin["introduction"], pin["change"]
    for sha in (intro, change, pin["source_blob"], pin["receipt_blob"]):
        require(re.fullmatch("[0-9a-f]{40}", sha), "invalid object id")
    parents = git("rev-list", "-1", "--parents", intro).decode().split()[1:]
    require(parents and all(key not in entries(p) for p in parents), "not first introduction")
    original = entries(intro)[key]
    # Earlier register merges sorted object keys. Require all introduction
    # fields to match, plus exact bytes from before this recovery exercise.
    baseline = entries("88ab5d317e9fb47b20677d5ade6bb890cf23fb45")[key]
    require(json.loads(original) == json.loads(baseline), "introduced fields differ")
    require(baseline == entries("HEAD")[key], "original audit bytes differ")
    entry = json.loads(original)
    path, receipt = pin["source"], pin["receipt"]
    require(path in entry["artifacts"] and receipt.startswith("docs/proof/"), "artifact mismatch")
    git("merge-base", "--is-ancestor", change, intro)
    git("merge-base", "--is-ancestor", intro, "HEAD")
    touched = git("diff-tree", "--no-commit-id", "--name-only", "-r", change).decode().splitlines()
    require(path in touched and receipt in touched, "source and receipt not co-committed")
    for ref in (change, intro):
        for file, blob in ((path, pin["source_blob"]), (receipt, pin["receipt_blob"])):
            require(git("rev-parse", "--verify", f"{ref}:{file}").decode().strip() == blob,
                    f"wrong archived blob for {file}")
    lines = git("cat-file", "blob", pin["receipt_blob"]).decode("utf-8-sig").splitlines()
    verdicts = [(n, s) for n, s in enumerate(lines, 1) if s.startswith(("Passed!", "Failed!"))]
    require(verdicts == [(pin["line"], pin["result"])], "ambiguous or altered result")
    counts = COUNTS.fullmatch(pin["result"])
    require(counts, "unrecognized result syntax")
    failed, passed, skipped, total = map(int, counts.groups()[:4])
    require(total == failed + passed + skipped and total == passed > 0, "not all cases passed")
    return entry["shortname"], counts[5], passed


def main():
    rows = json.loads(PINS.read_text(encoding="utf-8"))
    require(rows and len({row["id"] for row in rows}) == len(rows), "empty or duplicate pins")
    for row in rows:
        name, suite, count = check(row)
        print(f'{row["id"]} {name} {suite} {count}/{count}')
    print(f"Checked {len(rows)} dated records. Counts may overlap. No test was rerun.")


if __name__ == "__main__":
    main()
