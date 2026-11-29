"""Harness mirroring upstream tests/ci/doc-references.test.ts.

Runs check_doc_references.py against fixtures and asserts exit codes and
messages: the checker exits non-zero on a dead reference, so a run that
cannot fail must be distinguishable from a run that found nothing — both
the exit code and the text matter. Runnable standalone
(`python tools/test_check_doc_references.py`) or under pytest.
"""

import os
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHECKER = os.path.join(ROOT, "tools", "check_doc_references.py")


def run(files=()):
    result = subprocess.run(
        [sys.executable, CHECKER, *files],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    return result.returncode == 0, result.stdout + result.stderr


def fixture(name, body):
    path = os.path.join(tempfile.mkdtemp(prefix="wwv-doc-references-"), name)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(body)
    return path


class DocReferencesTest(unittest.TestCase):
    def test_resolves_every_reference_this_repository_publishes(self):
        self.assertTrue(os.path.isfile(CHECKER))
        ok, output = run()
        self.assertTrue(ok, output)
        self.assertIn("all resolve", output)
        match = re.search(r"doc references: (\d+) files", output)
        # A pass is only meaningful if the check actually read the repository.
        self.assertGreater(int(match.group(1)) if match else 0, 100)

    def test_fails_on_pointer_to_internal_maintainer_material(self):
        target = "/".join([".agents", "research", "some-review.md"])
        file = fixture("internal.md", f"Notes live in `{target}`.\n")
        ok, output = run([file])
        self.assertFalse(ok, output)
        self.assertIn(target, output)
        self.assertIn("internal maintainer material", output)

    def test_fails_on_pointer_to_file_repository_does_not_have(self):
        target = "/".join([".agents", "rules", "does-not-exist.md"])
        file = fixture("missing.md", f"See `{target}` for the rules.\n")
        ok, output = run([file])
        self.assertFalse(ok, output)
        self.assertIn(target, output)

    def test_fails_on_relative_markdown_link_to_gone_path(self):
        file = fixture("link.md", "See [the guide](docs/guide-that-moved.md) for details.\n")
        ok, output = run([file])
        self.assertFalse(ok, output)
        self.assertIn("docs/guide-that-moved.md", output)

    def test_accepts_pointer_that_says_material_is_not_shipped(self):
        file = fixture(
            "disclaimer.md",
            "Internal maintainer notes (`.agents/context/`, not shipped in this repo).\n",
        )
        ok, _output = run([file])
        self.assertTrue(ok)


if __name__ == "__main__":
    unittest.main()
