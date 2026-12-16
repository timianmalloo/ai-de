#!/usr/bin/env python3
"""Check ai-de's retained pack extension and the one-dispatcher hook migration.

Run after updatepack. Tests use temporary audit roots and never alter project history.
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
AUDIT = ROOT / 'docs/ai-forward-pack/scripts/audit-log.py'
PROMPT_LOG = AUDIT.with_name('prompt-log.py')
HOOKS = ROOT / 'docs/ai-forward-pack/hooks'
PROMPT = {'id': 'al-0101', 'kind': 'prompt', 'session': 'fixture',
          'prompt': 'Use two  spaces.\nKeep \u2192 and the trailing space ', 'summary': 'fixture'}
CORRECTION = dict(PROMPT, id='al-0102', supersedes=PROMPT['id'],
                  goal='Capture the turn', done_when='The audit gate sees the goal', tier='T2')


def run(cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(args, cwd=cwd,
                          capture_output=True, text=True, encoding='utf-8', timeout=30)


def run_audit(cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return run(cwd, sys.executable, str(AUDIT), *args)


def write_audit_fixture(cwd: Path, *entries: dict | str) -> Path:
    log = cwd / 'docs/audit/audit-log.jsonl'
    log.parent.mkdir(parents=True, exist_ok=True)
    log.write_text(''.join((row if isinstance(row, str) else json.dumps(row)) + '\n'
                           for row in entries), encoding='utf-8', newline='\n')
    return log


class PackDeviations(unittest.TestCase):
    def test_append_preserves_supersedes_without_rewriting_original(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            common = ('--root', str(cwd / 'docs'), 'append', '--session', 'pack-deviation-test',
                      '--kind', 'command', '--skill', 'updatepack', '--prompt', 'fixture',
                      '--summary', 'fixture', '--shortname', 'fixture')
            first = run_audit(cwd, *common)
            self.assertEqual(first.returncode, 0, first.stderr)
            log = cwd / 'docs/audit/audit-log.jsonl'
            before = log.read_bytes()
            first_id = json.loads(before.splitlines()[0])['id']
            second = run_audit(cwd, *common, '--supersedes', first_id)
            self.assertEqual(second.returncode, 0, second.stderr)
            self.assertTrue(log.read_bytes().startswith(before))
            rows = [json.loads(line) for line in log.read_text(encoding='utf-8').splitlines()]
            self.assertEqual(len(rows), 2)
            self.assertEqual(rows[1]['supersedes'], first_id)

    def test_prompt_add_forwards_goal_fields_to_audit_writer(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            command = (sys.executable, str(PROMPT_LOG), 'add', '--session', 'fixture',
                       '--text', 'Keep two  spaces.\nKeep \u2192', '--quiet')
            result = run(cwd, *command, '--goal', CORRECTION['goal'],
                         '--tier', CORRECTION['tier'], '--done-when', CORRECTION['done_when'])
            self.assertEqual(result.returncode, 0, result.stderr)
            log = cwd / 'docs/audit/audit-log.jsonl'
            prefix = log.read_bytes()
            row = json.loads(prefix)
            for field in ('goal', 'tier', 'done_when', 'kind', 'session'):
                self.assertEqual(row[field], CORRECTION[field])
            self.assertEqual(row['prompt'], command[-2])
            check, report = self.selfcheck(cwd, '--session', 'fixture')
            self.assertEqual(check.returncode, 0, report)

            invalid = run(cwd, *command, '--tier', 'T9')
            self.assertEqual(invalid.returncode, 2, invalid.stderr)
            self.assertEqual(log.read_bytes(), prefix)
            legacy = run(cwd, *command)
            self.assertEqual(legacy.returncode, 0, legacy.stderr)
            self.assertTrue(log.read_bytes().startswith(prefix))
            legacy_row = json.loads(log.read_bytes().splitlines()[1])
            self.assertTrue({'goal', 'tier', 'done_when'}.isdisjoint(legacy_row))

    def selfcheck(self, cwd: Path, *args: str):
        result = run_audit(cwd, '--root', str(cwd / 'docs'), 'selfcheck',
                           '--gate', '--json', *args)
        self.assertIn(result.returncode, (0, 1), result.stderr)
        self.assertTrue(result.stdout, result.stderr)
        return result, json.loads(result.stdout)

    def test_later_matching_prompt_correction_clears_goal_state_gap(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            original = dict(PROMPT, datetime='2026-12-15T12:00:00Z')
            log = write_audit_fixture(cwd, original)
            prefix = log.read_bytes()
            result, report = self.selfcheck(cwd)
            self.assertEqual(result.returncode, 1, report)
            self.assertEqual([row['id'] for row in report['gaps']], [PROMPT['id']])

            command = ('--root', str(cwd / 'docs'), 'append', '--kind', 'prompt',
                       '--session', PROMPT['session'], '--shortname', 'correction',
                       '--summary', PROMPT['summary'], '--prompt', PROMPT['prompt'],
                       '--datetime', '2026-12-15T11:00:00Z', '--supersedes', PROMPT['id'],
                       '--goal', CORRECTION['goal'], '--done-when', CORRECTION['done_when'],
                       '--tier', CORRECTION['tier'], '--fan-out', '0')
            appended = run_audit(cwd, *command)
            self.assertEqual(appended.returncode, 0, appended.stderr)
            self.assertTrue(log.read_bytes().startswith(prefix))
            self.assertEqual(json.loads(log.read_bytes().splitlines()[1])['prompt'], PROMPT['prompt'])
            result, report = self.selfcheck(cwd, '--session', 'fixture')
            self.assertEqual(result.returncode, 0, report)
            self.assertEqual(report['substantive'], 2)
            self.assertEqual(report['gaps'], [])

    def test_invalid_corrections_leave_the_original_gap(self):
        cases = {
            'different session': (PROMPT, dict(CORRECTION, session='other')),
            'different kind': (PROMPT, dict(CORRECTION, kind='command')),
            'non-prompt original': (dict(PROMPT, kind='command'), CORRECTION),
            'different prompt whitespace': (PROMPT, dict(CORRECTION, prompt=PROMPT['prompt'].strip())),
            'earlier row': (CORRECTION, PROMPT),
            'wrong target': (PROMPT, dict(CORRECTION, supersedes='al-010')),
            'missing target': (PROMPT, {k: v for k, v in CORRECTION.items() if k != 'supersedes'}),
            'malformed target': (PROMPT, dict(CORRECTION, supersedes=[PROMPT['id']])),
            'malformed JSON': (PROMPT, '{"supersedes": "al-0101"'),
            'non-object JSON': (PROMPT, '[]'),
            'malformed cap': (PROMPT, dict(CORRECTION, fan_out='invalid')),
            'negative cap': (PROMPT, dict(CORRECTION, fan_out=-1)),
            'over cap': (PROMPT, dict(CORRECTION, fan_out=0, agent_runs=[{'agent': 'fixture'}])),
            'missing cap': (PROMPT, dict(CORRECTION, agent_runs=[{'agent': 'fixture'}])),
            'dropped runs': (PROMPT, dict(CORRECTION, fan_out=0, parallelism={'unparseable_runs': 1})),
            'malformed parallelism': (PROMPT, dict(CORRECTION, fan_out=0, parallelism=['fixture'])),
            'malformed runs': (PROMPT, dict(CORRECTION, fan_out=1, agent_runs=['fixture'])),
            'ambiguous target': (PROMPT, dict(PROMPT, kind='compilation'), CORRECTION),
            'duplicate correction id': (PROMPT, CORRECTION, dict(CORRECTION, kind='compilation')),
        }
        for field, invalid in {'id': 102, 'goal': [], 'done_when': True, 'tier': 'T9'}.items():
            cases[f'missing {field}'] = (PROMPT, {k: v for k, v in CORRECTION.items() if k != field})
            cases[f'blank {field}'] = (PROMPT, dict(CORRECTION, **{field: ' \t'}))
            cases[f'invalid {field}'] = (PROMPT, dict(CORRECTION, **{field: invalid}))
        cases['missing original id'] = ({k: v for k, v in PROMPT.items() if k != 'id'}, CORRECTION)
        cases['only indirect correction'] = (
            PROMPT, dict(CORRECTION, goal=''), dict(CORRECTION, id='al-0103', supersedes=CORRECTION['id']))
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            for name, entries in cases.items():
                with self.subTest(name=name):
                    write_audit_fixture(cwd, *entries)
                    result, report = self.selfcheck(cwd)
                    self.assertEqual(result.returncode, 1, report)
                    original_id = None if name == 'missing original id' else PROMPT['id']
                    self.assertIn(original_id, [row['id'] for row in report['gaps']])

    def test_correction_keeps_original_tier_and_fan_out_findings(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            original = dict(PROMPT, done_when=CORRECTION['done_when'], fan_out=0,
                            agent_runs=[{'agent': 'fixture'}])
            for tier in (None, 'T9'):
                with self.subTest(tier=tier):
                    write_audit_fixture(cwd, dict(original, tier=tier), CORRECTION)
                    result, report = self.selfcheck(cwd)
                    self.assertEqual(result.returncode, 1, report)
                    self.assertEqual([row['id'] for row in report['tier_gaps']], [PROMPT['id']])
                    self.assertEqual([row['id'] for row in report['over_cap']], [PROMPT['id']])

    def test_since_preserves_baseline_and_checks_new_correction_rows(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            log = write_audit_fixture(cwd, PROMPT)
            for git_args in (('init', '-q'), ('add', str(log)),
                             ('-c', 'core.hooksPath=.git/no-hooks', '-c', 'commit.gpgsign=false',
                              '-c', 'user.name=Audit fixture', '-c', 'user.email=audit@example.test',
                              'commit', '-qm', 'audit baseline')):
                git = run(cwd, 'git', *git_args)
                self.assertEqual(git.returncode, 0, git.stderr)
            result, report = self.selfcheck(cwd, '--since', 'HEAD')
            self.assertEqual(result.returncode, 0, report)
            with log.open('a', encoding='utf-8') as handle:
                handle.write(json.dumps(CORRECTION) + '\n')
            result, report = self.selfcheck(cwd, '--since', 'HEAD')
            self.assertEqual(result.returncode, 0, report)
            bad = dict(CORRECTION, id='al-0103', done_when='')
            with log.open('a', encoding='utf-8') as handle:
                handle.write(json.dumps(bad) + '\n')
            result, report = self.selfcheck(cwd, '--since', 'HEAD')
            self.assertEqual(result.returncode, 1, report)
            self.assertEqual([row['id'] for row in report['gaps']], [bad['id']])
            self.assertEqual([row['id'] for row in report['invalid_corrections']], [bad['id']])

    def test_default_fallback_contains_only_jsonl(self):
        with tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            result = run_audit(cwd, 'append', '--session', 'pack-deviation-test',
                               '--prompt', 'fixture', '--summary', 'fixture', '--shortname', 'fixture')
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertFalse((cwd / 'docs').exists())
            files = {path.name for path in (cwd / '.agents/log/audit').iterdir()}
            self.assertEqual(files, {'audit-log.jsonl'})

    def test_native_hooks_have_no_absorbed_identity_guard(self):
        paths = (ROOT / '.github/hooks/ai-forward.json', ROOT / '.grok/hooks/ai-forward.json',
                 HOOKS / 'copilot.ai-forward-hooks.json')
        for path in paths:
            with self.subTest(path=path.relative_to(ROOT)):
                text = path.read_text(encoding='utf-8')
                json.loads(text)
                self.assertIn('dispatch.py', text)
                self.assertFalse('run-hook.sh git-identity-guard.py' in text,
                                 f'{path.relative_to(ROOT)} still runs a guard absorbed by the dispatcher.')

    def test_dispatcher_retains_identity_refusal(self):
        for host in ('claude', 'grok', 'copilot'):
            with self.subTest(host=host):
                event = 'preToolUse' if host == 'copilot' else 'PreToolUse'
                payload = {'tool_input': {'command': 'git config user.name fixture'},
                           'toolArgs': {'command': 'git config user.name fixture'}}
                env = dict(os.environ)
                for key in ('AGENT_SESSION', 'AIDE_SESSION', 'COORD_ROOT'):
                    env.pop(key, None)
                result = subprocess.run([sys.executable, str(HOOKS / 'dispatch.py'), '--host', host,
                                         '--event', event], input=json.dumps(payload), env=env,
                                        capture_output=True, text=True, encoding='utf-8', timeout=30)
                self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
                self.assertIn('PK-07', result.stderr)


if __name__ == '__main__':
    unittest.main(verbosity=2)
