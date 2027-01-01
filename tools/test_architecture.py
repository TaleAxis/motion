"""Verify the headless motion boundary using the declarations Cargo resolves."""
import json
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]


def check_dependencies(dependencies):
    for dep in dependencies:
        if dep["kind"] != "dev":
            raise ValueError(f"taleaxis-motion must use only std, found {dep['name']}")


class ArchitectureTests(unittest.TestCase):
    def test_motion_has_no_runtime_or_build_dependencies(self):
        raw = subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"], cwd=ROOT
        )
        # This includes optional, renamed, and target-specific declarations.
        packages = json.loads(raw)["packages"]
        self.assertEqual([p["name"] for p in packages], ["taleaxis-motion"])
        check_dependencies(packages[0]["dependencies"])

    def test_disabled_renderer_and_build_dependencies_are_rejected(self):
        for kind in [None, "build"]:
            with self.subTest(kind=kind), self.assertRaisesRegex(ValueError, "bevy"):
                check_dependencies([{
                    "name": "bevy", "kind": kind, "rename": "graphics",
                    "optional": True, "target": "cfg(windows)",
                }])

    def test_test_only_helpers_do_not_ship(self):
        check_dependencies([{"name": "fixture", "kind": "dev"}])


if __name__ == "__main__":
    unittest.main()
