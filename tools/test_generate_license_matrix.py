import csv
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "tools" / "generate_license_matrix.py"
MATRIX = ROOT / "sources-license-matrix.csv"


class LicenseMatrixTest(unittest.TestCase):
    def test_matrix_has_review_schema_and_200_core_rows(self):
        result = subprocess.run([sys.executable, str(SCRIPT)], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        with MATRIX.open(encoding="utf-8") as handle:
            rows = list(csv.DictReader(handle))
        self.assertEqual(len(rows), 200)
        self.assertEqual(rows[0].keys(), {"id", "license", "redistributable", "attribution", "notes"})
        self.assertTrue(all(row["redistributable"] in {"y", "n", "unknown"} for row in rows))
        self.assertTrue(all(row["id"].startswith("earth.") for row in rows))
        self.assertIn("earth.coinbase-bitcoin-orderbook", {row["id"] for row in rows[:20]})
        self.assertGreater(sum(row["redistributable"] == "n" for row in rows), 100)
        self.assertGreater(sum(row["redistributable"] == "y" for row in rows), 10)

    def test_generation_is_deterministic(self):
        before = MATRIX.read_bytes()
        result = subprocess.run([sys.executable, str(SCRIPT)], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(before, MATRIX.read_bytes())


if __name__ == "__main__":
    unittest.main()
