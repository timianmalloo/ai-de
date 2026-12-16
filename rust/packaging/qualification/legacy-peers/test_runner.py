import importlib.util
from pathlib import Path
import unittest


class Boundaries(unittest.TestCase):
    def test_admission(self):
        spec = importlib.util.spec_from_file_location('runner', Path(__file__).with_name('runner.py'))
        runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(runner)
        for value in ['aide-production', '../escape', 'aide-legacy-qa-', 'aide-legacy-qa-x/y']:
            with self.assertRaises(ValueError):
                runner.test_pipe(value)
        self.assertEqual('aide-legacy-qa-abc123', runner.test_pipe('aide-legacy-qa-abc123'))
        self.assertRegex(runner.root_name('peers'), r'^aide-recovery-peers-[a-f0-9]{32}$')


if __name__ == '__main__':
    unittest.main()
