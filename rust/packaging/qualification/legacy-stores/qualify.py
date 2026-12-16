"""Build and exercise the historical C# store APIs on disposable Windows copies."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import uuid


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
PINS = {
    1: "f137c20e8b0840ead702005b0ebbf6f258f7f779",
    2: "beae78d18daa6632374106b8905bb4ec1575963e",
}
SDK = "10.0.303"
BODIES = [
    "first synthetic revision\n\nUnicode: café",
    "second synthetic revision\n\nUnicode: λ",
    "Rust candidate revision\n\nUnicode: 東京\n",
]
CARGO = ["cargo", "build", "--manifest-path", "rust/Cargo.toml", "--locked", "--offline",
         "-p", "aide-desktop", "--bin", "aide-recover", "--bin", "aide-daemon"]


class QualificationError(Exception):
    pass


def check(condition, name):
    if not condition:
        raise QualificationError(name)


def run(args, *, label, cwd=REPO, data=None, env=None, deadline=180):
    result = subprocess.run(args, cwd=cwd, input=data, capture_output=True, env=env,
                            timeout=deadline)
    if result.returncode:
        # Native outputs can contain workspace paths or fence tokens. Expose only stable codes
        # from recovery, and compiler diagnostic codes from build tools.
        diagnostics = sorted(set(re.findall(
            rb'"code":"([A-Z_]+)"|\b((?:CS|MSB|NU|NETSDK)\d{4})\b',
            result.stderr + b"\n" + result.stdout)))
        codes = ",".join((a or b).decode("ascii") for a, b in diagnostics)
        marker = re.search(rb'W5_CHECK ([a-zA-Z0-9 /_-]+)', result.stderr)
        if marker:
            codes = marker[1].decode('ascii')
        raise QualificationError(f"{label}: exit {result.returncode} ({codes or 'no stable code'})")
    return result.stdout


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def body_sha(body):
    return hashlib.sha256(body.encode("utf-8")).hexdigest()


def closed(path):
    check(path.is_file() and not any(path.with_name(path.name + suffix).exists()
          for suffix in ("-wal", "-shm", "-journal")), "expected a closed database without sidecars")


def build_fixture(scratch, schema):
    export = scratch / f"schema-{schema}"
    export.mkdir()
    archive = scratch / f"schema-{schema}.tar"
    paths = ["global.json", "Directory.Build.props", "src/AiDe.Core"]
    if schema == 2:
        paths += ["Directory.Build.rsp", "Directory.Packages.props"]
    run(["git", "archive", "--format=tar", "-o", archive, PINS[schema], "--", *paths],
        label=f"export schema {schema}")
    with tarfile.open(archive) as bundle:
        bundle.extractall(export, filter="data")
    archive.unlink()
    (export / "global.json").write_text(json.dumps({"sdk": {"version": SDK, "rollForward": "disable"}}))
    app = export / "fixture"
    app.mkdir()
    shutil.copyfile(HERE / "Fixture.cs", app / "Fixture.cs")
    project = app / "Fixture.csproj"
    symbol = "SCHEMA2" if schema == 2 else "SCHEMA1"
    project.write_text(f"""<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <ImplicitUsings>enable</ImplicitUsings>
    <Nullable>enable</Nullable>
    <DefineConstants>{symbol}</DefineConstants>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../src/AiDe.Core/AiDe.Core.csproj" />
  </ItemGroup>
</Project>
""", encoding="utf-8")
    sources = scratch / "offline-source"
    sources.mkdir(exist_ok=True)
    config = scratch / "NuGet.Config"
    config.write_text("<configuration><packageSources><clear /></packageSources></configuration>",
                      encoding="utf-8")
    env = os.environ | {
        "DOTNET_CLI_HOME": str(scratch / "dotnet-home"),
        "NUGET_PACKAGES": os.environ.get("NUGET_PACKAGES", str(Path.home() / ".nuget/packages")),
        "NUGET_HTTP_CACHE_PATH": str(scratch / "nuget-http-cache"),
        "NUGET_PLUGINS_CACHE_PATH": str(scratch / "nuget-plugins-cache"),
        "NUGET_SCRATCH": str(scratch / "nuget-scratch"),
        "DOTNET_NOLOGO": "1",
        "DOTNET_CLI_TELEMETRY_OPTOUT": "1",
        "DOTNET_SKIP_FIRST_TIME_EXPERIENCE": "1",
        "MSBuildEnableWorkloadResolver": "false",
    }
    version = run(["dotnet", "--version"], label="SDK version", cwd=export, env=env)
    check(version.strip().decode() == SDK, "unexpected .NET SDK")
    run(["dotnet", "restore", project, "--source", sources, "--configfile", config, "-p:NuGetAudit=false",
         "-nodeReuse:false"], label=f"restore schema {schema}", cwd=export, env=env)
    run(["dotnet", "build", project, "-c", "Release", "--no-restore", "-nodeReuse:false",
         f"-p:PathMap={export}=/_/"], label=f"build schema {schema}", cwd=export, env=env)
    dll = app / "bin/Release/net10.0/Fixture.dll"
    core = dll.with_name("AiDe.Core.dll")
    check(sha(core) == sha(export / "src/AiDe.Core/bin/Release/net10.0/AiDe.Core.dll"),
          "fixture did not load the exported pin's build output")
    return dll, {"schema": schema, "wire": schema + 1, "commit": PINS[schema],
                 "assembly": core.name, "sha256": sha(core)}


def csharp(dll, action, db, workspace):
    output = run(["dotnet", dll, action, db.name, workspace], cwd=db.parent,
                 label=f"C# {action} {db.name}")
    closed(db)
    return json.loads(output)


def original_read(dll, source, destination, workspace):
    closed(source)
    shutil.copyfile(source, destination)
    return csharp(dll, "read", destination, workspace)


def new_root():
    # Rust checks the exact Win32 temp parent and refuses reparses in its ancestry.
    temp = Path(os.environ.get("TMP") or os.environ.get("TEMP") or tempfile.gettempdir())
    check(temp.is_absolute() and len(temp.drive) == 2 and str(temp).isascii(),
          "Windows system temp must be an absolute ASCII drive path")
    check(not any(p.lstat().st_file_attributes & 0x400 for p in (temp, *temp.parents)),
          "Windows system temp has a reparse point")
    check(temp.resolve() == temp and not temp.is_relative_to(REPO),
          "scratch directory must be an exact path outside checkout")
    root = temp / f"aide-recovery-{uuid.uuid4().hex}"
    root.mkdir()
    return root


def make_fixture(root, exercise):
    workspace = str(root / "synthetic-workspace")
    with tempfile.TemporaryDirectory(prefix="build-", dir=root) as build:
        scratch = Path(build)
        v1, v1_hash = build_fixture(scratch, 1)
        v2, v2_hash = build_fixture(scratch, 2)
        schema1 = scratch / "schema1.db"
        seed = csharp(v1, "seed", schema1, workspace)
        old = original_read(v1, schema1, scratch / "schema1-read.db", workspace)
        check(seed["workspace"] == old["workspace"] and old["revision"] == 1, "schema-1 readback")
        migrated_source = scratch / "migrated.db"
        shutil.copyfile(schema1, migrated_source)
        migrated = csharp(v2, "migrate", migrated_source, workspace)
        original = original_read(v2, migrated_source, scratch / "schema2-read.db", workspace)
        legacy = root / "legacy.db"
        shutil.copyfile(migrated_source, legacy)
        closed(legacy)
        check(migrated["workspace"] == old["workspace"] == original["workspace"],
              "workspace identity across original builds")
        verify_original(original, 2)
        fixture = {
            "root": str(root), "workspace_path": workspace, "workspace_id": original["workspace"],
            "notebook_id": original["notebook"], "revision": 2, "schema": 2,
            "legacy_sha256": sha(legacy), "originals": [v1_hash, v2_hash],
            "expected": {
                "revisions": [{"revision": row["revisionNo"], "body": row["body"],
                               "parent": row["parentRevisionNo"], "sha256": row["bodySha"],
                               "sequence": row["ingressSeq"]} for row in original["revisions"]],
                "attempts": [{"dispatch_key": row["dispatchKey"], "revision": row["revisionNo"],
                              "sequence": row["ingressSeq"], "route": row["routeFingerprint"]}
                             for row in original["attempts"]],
                "pending_dispatch_keys": original["pendingKeys"],
                "observed_dispatch_state": original["observedState"],
                "owner_journey_id": original["dimension"]["ownerJourneyId"],
            },
        }
        if exercise:
            return qualify(root, fixture, original, v2, scratch)
    check(set(root.iterdir()) == {legacy}, "fixture root contains more than legacy.db")
    return fixture


def verify_original(view, count):
    rows = view["revisions"]
    check(len(rows) == count and view["latest"] == rows[-1], "original C# revision count/head")
    for number, row in enumerate(rows, 1):
        body = BODIES[number - 1]
        check((row["notebookId"], row["revisionNo"], row["body"],
               row["parentRevisionNo"], row["bodySha"]) ==
              (view["notebook"], number, body, None if number == 1 else number - 1,
               None if number == 1 else body_sha(body)), "original C# revision values")
    first, second = view["attempts"]
    check([(a["dispatchKey"], a["revisionNo"], a["routeFingerprint"]) for a in (first, second)] ==
          [("w5-pending", 1, None), ("w5-observed", 2, "pty")], "original C# attempt identity/order")
    for row in (first, second):
        check(row["workspaceId"] == view["workspace"] and row["notebookId"] == view["notebook"] and
              row["sessionId"] == "w5-session" and row["sessionGeneration"] == 1 and
              all(row[key] is None for key in ("projectionSha", "profileKey", "scopeSnapshot",
                                              "parentDispatchKey", "queuedAfterDispatchKey")),
              "original C# scope and unknowns")
    outcomes = view["outcomes"]
    check(len(outcomes) == 2 and view["observedState"] == "PtyWriteAccepted", "original C# outcome fold")
    check(all(o["dispatchKey"] == "w5-observed" and o["cause"] is None and o["detail"] is None
              for o in outcomes), "original C# outcome unknowns")
    order = [rows[0], first, rows[1], second, *outcomes, *rows[2:]]
    sequence = [row["ingressSeq"] for row in order]
    check(sequence == sorted(set(sequence)), "original C# cross-table ingress order")



def revision_from_rust(record):
    row = record["values"]
    check(record["table"] == "prompt_revision_fact" and record["sequence"] == row["ingress_seq"],
          "Rust revision envelope")
    return {
        "notebookId": row["draft_id"], "revisionNo": row["revision_no"], "body": row["body"],
        "parentRevisionNo": row["parent_revision_no"], "bodySha": row["body_sha"],
        "ingressSeq": row["ingress_seq"], "savedAt": row["saved_at"],
    }


def history(raw, fixture, phase):
    header, *rows, end = [json.loads(line) for line in raw.splitlines()]
    check(header["kind"] == "header" and header["format"] == "aide-recovery/1" and
          (header["workspace"], header["source_sha256"], header["phase"]) ==
          (fixture["workspace_id"], fixture["legacy_sha256"], phase), "Rust history header")
    check(end == {"kind": "end", "count": len(rows)} and
          all(row["kind"] == "record" for row in rows), "Rust history completeness")
    sequences = [row["sequence"] for row in rows]
    check(sequences == sorted(sequences) and all(0 <= seq <= header["ingress_sequence"] for seq in sequences),
          "Rust history sequence")
    return rows


def check_attempts(rows, view):
    attempts = [row["values"] for row in rows if row["table"] == "dispatch_attempt_fact"]
    outcomes = [row["values"] for row in rows if row["table"] == "dispatch_outcome_fact"]
    check(len(attempts) == len(view["attempts"]) and len(outcomes) == len(view["outcomes"]),
          "Rust attempt and outcome counts, including unresolved attempt")
    for rust, cs in zip(attempts, view["attempts"], strict=True):
        check(rust == {
            "dispatch_key": cs["dispatchKey"], "workspace_id": cs["workspaceId"],
            "workspace_epoch": cs["workspaceEpoch"], "draft_id": cs["notebookId"],
            "revision_no": cs["revisionNo"], "session_id": cs["sessionId"],
            "session_generation": cs["sessionGeneration"], "attempted_at": cs["attemptedAt"],
            "projection_sha": cs["projectionSha"], "route_fingerprint": cs["routeFingerprint"],
            "profile_key": cs["profileKey"], "scope_snapshot": cs["scopeSnapshot"],
            "parent_dispatch_key": cs["parentDispatchKey"],
            "queued_after_dispatch_key": cs["queuedAfterDispatchKey"],
            "ingress_seq": cs["ingressSeq"],
        }, "Rust and C# attempt rows agree")
    for rust, cs in zip(outcomes, view["outcomes"], strict=True):
        check(rust == {
            "dispatch_key": cs["dispatchKey"], "state": cs["state"], "error_code": cs["errorCode"],
            "cause": cs["cause"], "detail": cs["detail"], "ingress_seq": cs["ingressSeq"],
            "recorded_at": cs["recordedAt"],
        }, "Rust and C# outcome rows agree")


def expect_refusal(args, code, *, data=None):
    process = subprocess.run(args, cwd=REPO, input=data, capture_output=True, timeout=30)
    diagnostics = [json.loads(line) for line in process.stderr.splitlines()]
    check(process.returncode == 1 and not process.stdout and diagnostics and
          diagnostics[-1].get("code") == code, f"expected Rust refusal {code}")
    return {"exit": process.returncode, "code": code}


def check_daemon(exe, root, fixture, expected, scratch):
    endpoint = "w5-" + uuid.uuid4().hex
    workspace = fixture["workspace_path"]
    ready_file = scratch / "daemon-ready.json"
    with ready_file.open("wb") as ready_sink, subprocess.Popen(
        [exe, "serve", root, workspace, endpoint], cwd=REPO, stdin=subprocess.DEVNULL,
        stdout=ready_sink, stderr=subprocess.DEVNULL,
    ) as server:
        try:
            deadline = time.monotonic() + 15
            while time.monotonic() < deadline and server.poll() is None:
                line = ready_file.read_bytes()
                if line.endswith(b"\n"):
                    break
                time.sleep(0.05)
            else:
                raise QualificationError("Rust v1 daemon did not become ready")
            ready = json.loads(line)
            check(ready == {"pid": server.pid, "endpoint": endpoint, "version": 1},
                  "Rust v1 daemon advertised unexpected identity")
            for selector, revision in (("1", expected[0]), ("latest", expected[-1])):
                reply = json.loads(run([exe, "client", endpoint, str(server.pid), workspace,
                                        "notebook.open", fixture["notebook_id"], selector],
                                       label="Rust v1 daemon notebook.open", deadline=30))
                check(reply == {
                    "notebook": revision["notebookId"], "revision": revision["revisionNo"],
                    "parent": revision["parentRevisionNo"], "sequence": revision["ingressSeq"],
                    "body_sha": revision["bodySha"], "body": revision["body"],
                }, "Rust v1 daemon and original C# revision agree")
        finally:
            if server.poll() is None:
                server.terminate()
            server.wait(timeout=15)
    return {"version": 1, "operation": "notebook.open", "selectors": ["1", "latest"]}


def qualify(root, fixture, original, reader, scratch):
    target = scratch / "cargo-target"
    run([*CARGO, "--target-dir", target], label="offline Cargo build")
    recover = target / "debug/aide-recover.exe"
    daemon = target / "debug/aide-daemon.exe"
    workspace = fixture["workspace_path"]
    notebook = fixture["notebook_id"]
    legacy = root / "legacy.db"
    recovered = root / "recovery.db"

    def recovery(op, *args, data=None):
        return run([recover, op, root, workspace, *args], data=data, label=f"Rust recovery {op}")

    # Red first against an actual, readable store with the wrong workspace identity.
    refusal = expect_refusal([recover, "import", root, str(root / "wrong-synthetic-workspace")],
                             "WRONG_WORKSPACE")
    check(not recovered.exists() and sha(legacy) == fixture["legacy_sha256"], "wrong scope published a copy")
    imported = json.loads(recovery("import"))
    check((imported["workspace"], imported["source_sha256"], imported["phase"], imported["epoch"]) ==
          (fixture["workspace_id"], fixture["legacy_sha256"], "imported", 1), "Rust imported status")
    imported_read = history(recovery("read", notebook), fixture, "imported")
    check([revision_from_rust(row) for row in imported_read] == original["revisions"],
          "Rust baseline revisions match original C#")
    baseline = history(recovery("export"), fixture, "imported")
    check_attempts(baseline, original)

    # The same original C# reader and oracle must reject an otherwise valid pre-append copy.
    before = original_read(reader, recovered, scratch / "pre-append-read.db", workspace)
    try:
        verify_original(before, 3)
    except QualificationError as error:
        check(str(error) == "original C# revision count/head", "red failed for an unrelated check")
    else:
        raise QualificationError("candidate-head oracle passed before append")

    candidate = json.loads(recovery("upgrade", imported["token"]))
    check((candidate["phase"], candidate["epoch"]) == ("candidate", 2), "Rust upgraded status")
    data = BODIES[2].encode("utf-8")
    append = json.loads(recovery("append", candidate["token"], notebook, "3", data=data))
    check(append == {"sequence": imported["ingress_sequence"] + 1, "replayed": False},
          "Rust candidate append receipt")
    replay = json.loads(recovery("append", candidate["token"], notebook, "3", data=data))
    check(replay == {"sequence": append["sequence"], "replayed": True}, "Rust candidate retry")
    candidate_rows = history(recovery("export"), fixture, "candidate")
    check(candidate_rows[:-1] == baseline and len(candidate_rows) == len(baseline) + 1,
          "candidate adds exactly one fact")

    rollback = json.loads(recovery("rollback", candidate["token"]))
    check((rollback["phase"], rollback["epoch"], rollback["ingress_sequence"]) ==
          ("recovered", 3, append["sequence"]), "Rust rolled-back status")
    stale = expect_refusal([recover, "append", root, workspace, candidate["token"], notebook, "4"],
                           "STALE_TOKEN", data=data)
    fenced = expect_refusal([recover, "append", root, workspace, rollback["token"], notebook, "4"],
                            "INVALID_PHASE", data=data)
    rolled_back = history(recovery("export"), fixture, "recovered")
    check(rolled_back == candidate_rows and sha(legacy) == fixture["legacy_sha256"],
          "rollback preserves facts and original bytes")

    recovery_sha = sha(recovered)
    after = original_read(reader, recovered, scratch / "recovered-read.db", workspace)
    verify_original(after, 3)
    expected_after = dict(original, revisions=after["revisions"], latest=after["latest"])
    check(after == expected_after and after["revisions"][:2] == original["revisions"],
          "original C# sees exactly the appended revision")
    check([revision_from_rust(row) for row in history(recovery("read", notebook), fixture, "recovered")]
          == after["revisions"], "Rust rollback read matches original C# revisions")
    check(revision_from_rust(rolled_back[-1]) == after["latest"], "Rust export matches original C# head")
    check_attempts(rolled_back, after)
    daemon_receipt = check_daemon(daemon, root, fixture, after["revisions"], scratch)
    closed(recovered)
    check(sha(recovered) == recovery_sha, "readback changed the recovery database")

    return {
        "originals": fixture["originals"], "legacy_sha256": fixture["legacy_sha256"],
        "notebook_id": notebook, "fixture_revision": fixture["revision"],
        "revision_receipts": [{"revision": row["revisionNo"], "parent": row["parentRevisionNo"],
                               "sequence": row["ingressSeq"], "sha256": row["bodySha"]}
                              for row in after["revisions"]],
        "pending_dispatch_keys": after["pendingKeys"],
        "outcomes": [row["state"] for row in after["outcomes"]],
        "export_counts": [len(baseline), len(candidate_rows), len(rolled_back)],
        "recovery_epochs": [imported["epoch"], candidate["epoch"], rollback["epoch"]],
        "append": append, "replay": replay, "refusals": [refusal, stale, fenced],
        "candidate_head_red": "original C# revision count/head",
        "daemon": daemon_receipt,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["fixture", "qualify"])
    args = parser.parse_args()
    exercise = args.mode == "qualify"
    check(os.name == "nt", "qualification requires Windows")
    root = new_root()
    retained = False
    try:
        result = make_fixture(root, exercise)
        print(json.dumps(result))
        retained = not exercise
    finally:
        if not retained:
            check(root.resolve() == root and root.name.startswith("aide-recovery-"),
                  "temporary root changed before cleanup")
            shutil.rmtree(root)


if __name__ == "__main__":
    try:
        main()
    except QualificationError as error:
        sys.exit(str(error))
    except (OSError, subprocess.TimeoutExpired, ValueError, KeyError, TypeError):
        sys.exit("qualification failed before a complete receipt (I/O, timeout, or invalid reply)")
