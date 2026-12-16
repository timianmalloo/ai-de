import importlib.util
from pathlib import Path
import unittest


class Boundaries(unittest.TestCase):
    def setUp(self):
        spec = importlib.util.spec_from_file_location('runner', Path(__file__).with_name('runner.py'))
        runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(runner)
        self.runner = runner

    def test_payload_is_checked(self):
        for major, op, data in [(2, 'epoch', 1), (2, 'ping', 'false'), (3, 'epoch', True),
                                (3, 'attempt.read', {'receipt': {}})]:
            with self.subTest(major=major, op=op), self.assertRaises(ValueError):
                self.runner.check_reply(major, op, {'ok': True, 'payload': data})

    def test_admission(self):
        runner = self.runner
        for value in ['aide-production', '../escape', 'aide-legacy-qa-', 'aide-legacy-qa-x/y']:
            with self.assertRaises(ValueError):
                runner.test_pipe(value)
        self.assertEqual('aide-legacy-qa-abc123', runner.test_pipe('aide-legacy-qa-abc123'))
        self.assertRegex(runner.root_name('peers'), r'^aide-recovery-peers-[a-f0-9]{32}$')


if __name__ == '__main__':
    unittest.main()
