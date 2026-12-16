"""Original schema-2 writer -> Rust recovery copy -> original C# reader."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--peer', required=True, type=Path)
    parser.add_argument('--recover', required=True, type=Path)
    args = parser.parse_args()
    peer = args.peer.resolve(strict=True)
    recover = args.recover.resolve(strict=True)
    root = Path(tempfile.mkdtemp(prefix='aide-recovery-cross-')).resolve()
    (root / 'peer-owned').touch()
    print(root, flush=True)
    seeded = subprocess.check_output(['dotnet', str(peer), 'seed', 'aide-legacy-qa-seed', str(root)], text=True, timeout=30)
    metadata = json.loads(seeded)
    (root / 'fixture.json').write_text(seeded)
    workspace = metadata['workspace']
    assert workspace.isascii()
    assert not list(root.glob('legacy.db-*')), 'source must be closed without sidecars'
    def invoke(operation, *extra, body=None):
        result = subprocess.run([str(recover), operation, str(root), workspace, *extra], input=body,
                                text=True, capture_output=True, timeout=30)
        if result.returncode:
            raise RuntimeError(f'{operation} failed with exit {result.returncode}')
        value = json.loads(result.stdout)
        safe = {key: val for key, val in value.items() if key != 'token'}
        (root / f'{operation}.json').write_text(json.dumps(safe, indent=2))
        return value
    state = invoke('import')
    state = invoke('upgrade', state['token'])
    invoke('append', state['token'], 'peer-notebook', '2', body='candidate peer revision')
    state = invoke('read')
    invoke('rollback', state['token'])
    # Each original reader gets a separate closed copy; never opens recovery.db itself.
    copy = Path(tempfile.mkdtemp(prefix='aide-recovery-reader-')).resolve()
    (copy / 'peer-owned').touch()
    shutil.copyfile(root / 'recovery.db', copy / 'legacy.db')
    readback = subprocess.check_output(['dotnet', str(peer), 'read-copy', 'aide-legacy-qa-read', str(copy)], text=True, timeout=30)
    (root / 'csharp-readback.json').write_text(readback)
    value = json.loads(readback)['latest']['Revision']
    assert value['RevisionNo'] == 2 and value['Body'] == 'candidate peer revision', value
    print('original reader retained candidate revision after rollback', flush=True)


if __name__ == '__main__':
    main()
