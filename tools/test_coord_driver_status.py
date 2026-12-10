import importlib.util
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


SCRIPTS = Path(__file__).resolve().parents[1] / "docs" / "ai-forward-pack" / "scripts"


class DriverStatusTests(unittest.TestCase):
    def test_driver_status_builtin_and_custom_names_reports_only_unavailable_driver(self):
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            git_env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
            git_env.update(
                GIT_CONFIG_NOSYSTEM="1",
                GIT_CONFIG_GLOBAL=os.devnull,
                GIT_ATTR_NOSYSTEM="1",
            )
            with patch.dict(os.environ, git_env, clear=True):
                subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
                subprocess.run(
                    ["git", "config", "merge.custom.driver", "true"],
                    cwd=repo,
                    check=True,
                )
                drivers = ("binary", "custom", "missing", "text", "union")
                (repo / ".gitattributes").write_text(
                    "".join(f"{driver}.dat merge={driver}\n" for driver in drivers),
                    encoding="ascii",
                )
                for driver in drivers:
                    (repo / f"{driver}.dat").touch()
                subprocess.run(["git", "add", "."], cwd=repo, check=True)

                spec = importlib.util.spec_from_file_location("coord_core", SCRIPTS / "coord-core.py")
                with patch("sys.path", [str(SCRIPTS), *sys.path]):
                    coord = importlib.util.module_from_spec(spec)
                    spec.loader.exec_module(coord)
                status = coord.driver_status(repo)

                self.assertEqual(["missing"], status["missing"])
                self.assertEqual(["custom"], status["registered"])
                self.assertEqual(list(drivers), status["declared"])
                self.assertEqual(["binary", "text", "union"], status["built_in"])


if __name__ == "__main__":
    unittest.main()
