"""Export and run pinned original peers. All build and runtime state is temporary."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
import time
import zipfile
import uuid

PINS = {2: 'f137c20e8b0840ead702005b0ebbf6f258f7f779',
        3: 'beae78d18daa6632374106b8905bb4ec1575963e'}
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]


def root_name(label):
    return 'aide-recovery-' + label + '-' + uuid.uuid4().hex


def disposable_root(label):
    root = Path(tempfile.gettempdir()).resolve() / root_name(label)
    root.mkdir()
    return root


def test_pipe(name):
    if not re.fullmatch(r'aide-legacy-qa-[a-z0-9-]{1,80}', name):
        raise ValueError('isolated test pipe required')
    return name


def run(args, log, **kwargs):
    # stdout is the protocol. Timing and failure diagnostics are a distinct stream.
    with log.open('wb') as output, log.with_suffix(log.suffix + '.stderr').open('wb') as errors:
        subprocess.run(args, stdout=output, stderr=errors, check=True, timeout=180, **kwargs)


def build(root, major):
    export = root / f'v{major}'
    export.mkdir()
    archive = root / f'v{major}.zip'
    subprocess.run(['git', 'archive', '--format=zip', '-o', str(archive), PINS[major]], cwd=REPO, check=True)
    with zipfile.ZipFile(archive) as source:
        source.extractall(export)
    fixture = export / 'peer'
    fixture.mkdir()
    (fixture / 'Peer.cs').write_bytes((HERE / 'Peer.cs').read_bytes())
    (fixture / 'Peer.csproj').write_text('''<Project Sdk="Microsoft.NET.Sdk">
<PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework>
<ImplicitUsings>enable</ImplicitUsings><Nullable>enable</Nullable>
<EnableNETAnalyzers>false</EnableNETAnalyzers><TreatWarningsAsErrors>false</TreatWarningsAsErrors>
<DefineConstants>''' + ('V3' if major == 3 else 'V2') + '''</DefineConstants></PropertyGroup>
<ItemGroup><ProjectReference Include="../src/AiDe.Core/AiDe.Core.csproj" /></ItemGroup></Project>''', encoding='utf-8')
    run(['dotnet', 'build', str(fixture / 'Peer.csproj'), '-c', 'Release', '--nologo',
         '-p:TreatWarningsAsErrors=false'], root / f'build-v{major}.log', cwd=export)
    binary = fixture / 'bin/Release/net10.0/Peer.dll'
    hashes = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in binary.parent.glob('*.dll')}
    (root / f'hashes-v{major}.json').write_text(json.dumps({'pin': PINS[major], 'assemblies': hashes}, indent=2))
    return binary


def serve(command, output):
    log = output.open('w', encoding='utf-8')
    process = subprocess.Popen(command, stdout=log, stderr=log)
    until = time.monotonic() + 15
    while time.monotonic() < until:
        lines = output.read_text(encoding='utf-8').splitlines()
        if lines:
            try:
                ready = json.loads(lines[0])
                if isinstance(ready.get('pid'), int) and (ready.get('ready') or ready.get('versions') == [2, 3]):
                    return process, log, ready['pid']
            except (ValueError, KeyError):
                pass
        if process.poll() is not None:
            break
        time.sleep(.05)
    process.kill()
    process.wait()
    log.close()
    raise RuntimeError(f'no ready receipt: {output.name}')


def read_cases(major):
    cases = {"ping": None, "epoch": None, "describe": {"nodeId": "peer-node", "maxNeighbors": 4}}
    if major == 3:
        cases.update({"notebook.revision.latest": {"notebookId": "peer-notebook"},
                      "attempt.read": {"dispatchKey": "missing"}})
    return cases


def check_reply(major, op, row):
    """An OK flag is not evidence of payload compatibility."""
    if row.get("ok") is not True or row.get("errorCode") is not None:
        raise ValueError(f"v{major} {op}: operation failed")
    data = row["payload"]
    if major == 2 and not isinstance(data, str):
        raise ValueError("v2 reply must carry JSON text")
    if major == 2 and op != "ping":
        data = json.loads(data)
    if op == "ping":
        valid = data == "pong"
    elif op == "epoch":
        valid = type(data) is int and data > 0
    elif op == "describe":
        valid = (data["node"] == {"nodeId": "peer-node", "nodeKind": "file", "displayLabel": "Peer entry"}
                 and data["bounds"]["returnedNodes"] == 1 and data["neighbors"] == [])
    elif op == "notebook.revision.latest":
        rev = data["revision"]
        valid = (rev["notebookId"] == "peer-notebook" and rev["revisionNo"] == 1
                 and rev["body"] == "original peer revision" and rev["parentRevisionNo"] is None
                 and rev["bodySha"].lower() == hashlib.sha256(rev["body"].encode()).hexdigest())
    elif op == "attempt.read":
        valid = data == {"receipt": None}
    else:
        raise ValueError("unknown oracle")
    if not valid:
        raise ValueError(f"v{major} {op}: value mismatch")


def check_suite(major, rows):
    if [row["operation"] for row in rows] != list(read_cases(major)):
        raise ValueError("missing, extra or reordered replies")
    for row in rows:
        check_reply(major, row["operation"], row)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--rust-daemon', type=Path)
    parser.add_argument('--rust-recover', type=Path)
    args = parser.parse_args()
    if args.rust_daemon and not args.rust_recover:
        parser.error('--rust-daemon requires --rust-recover to admit a synthetic recovery copy')
    root = disposable_root('peers')
    (root / 'peer-owned').touch()
    (root / 'workspace').mkdir()
    print(root, flush=True)
    receipts = []
    binaries = {major: build(root, major) for major in PINS}
    if args.rust_daemon:
        run(['dotnet', str(binaries[3]), 'seed', 'aide-legacy-qa-seed', str(root)], root / 'fixture.json')
        imported = subprocess.run([str(args.rust_recover.resolve()), 'import', str(root), str(root / 'workspace')],
                                  capture_output=True, text=True, timeout=30)
        if imported.returncode:
            raise RuntimeError(f'recovery admission failed: exit {imported.returncode}')
        state = json.loads(imported.stdout)
        state.pop('token', None)
        (root / 'recovery-admission.json').write_text(json.dumps(state, indent=2))
    for major in PINS:
        binary = binaries[major]
        data = root / f'aide-recovery-v{major}'
        data.mkdir()
        (data / 'peer-owned').touch()
        (data / 'workspace').mkdir()
        pipe = test_pipe('aide-legacy-qa-' + root.name.lower() + f'-v{major}')
        server, log, pid = serve(['dotnet', str(binary), 'serve', pipe, str(data)], root / f'server-v{major}.log')
        try:
            target = root / f'same-v{major}.jsonl'
            run(['dotnet', str(binary), 'client', pipe, str(pid), str(data / 'workspace'), 'suite'], target)
            rows = [json.loads(line) for line in target.read_text().splitlines()]
            check_suite(major, rows)
            receipts.append({'major': major, 'same_major': rows})
            (root / 'receipts.json').write_text(json.dumps(receipts, indent=2))
            denied = subprocess.run(['dotnet', str(binary), 'client', pipe, '0', str(data / 'workspace'), 'ping'],
                                    capture_output=True, text=True, timeout=15)
            assert denied.returncode != 0 and 'server PID mismatch' in denied.stderr
            (root / f'wrong-pid-v{major}.json').write_text(json.dumps({'refused': True, 'exit': denied.returncode}))
            if major == 3:
                for op, payload in [('notebook.revision.latest', '{"notebookId":"missing"}'), ('attempt.read', '{"dispatchKey":"missing"}')]:
                    run(['dotnet', str(binary), 'client', pipe, str(pid), str(data / 'workspace'), op, payload], root / f'same-v3-{op}.json')
            if args.rust_daemon:
                for op, payload in read_cases(major).items():
                    command = [str(args.rust_daemon.resolve()), 'legacy-client', str(major), pipe, str(pid), str(data / 'workspace'), op]
                    if payload is not None:
                        command.append(json.dumps(payload))
                    run(command, root / f'rust-client-v{major}-{op}.json')
                    result = json.loads((root / f'rust-client-v{major}-{op}.json').read_text())
                    check_reply(major, op, result)
        finally:
            server.kill()
            server.wait()
            log.close()
        if args.rust_daemon:
            suffix = root.name.lower() + f'-rust-v{major}'
            server, log, pid = serve([str(args.rust_daemon.resolve()), 'legacy-serve', str(root), str(root / 'workspace'), suffix], root / f'rust-server-v{major}.log')
            try:
                run(['dotnet', str(binary), 'client', 'aide-legacy-qa-' + suffix, str(pid), str(root / 'workspace'), 'suite'], root / f'csharp-client-v{major}.jsonl')
                rows = [json.loads(line) for line in (root / f'csharp-client-v{major}.jsonl').read_text().splitlines()]
                check_suite(major, rows)
            finally:
                server.kill()
                server.wait()
                log.close()
    (root / 'receipts.json').write_text(json.dumps(receipts, indent=2))
    print('same-major verified; mixed=' + str(bool(args.rust_daemon)), flush=True)


if __name__ == '__main__':
    main()
