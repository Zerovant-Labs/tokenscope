#!/usr/bin/env python3
import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("n", Path(__file__).with_name("third-party-notices.py"))
n = importlib.util.module_from_spec(spec)
spec.loader.exec_module(n)


class Notices(unittest.TestCase):
    def test_dedupes_texts_and_names_missing(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            for crate in ("a", "b"):
                (t / crate).mkdir()
                (t / crate / "LICENSE-MIT").write_text("MIT text\n")
            (t / "c").mkdir()
            (t / "c" / "lib.rs").write_text("fn main() {}")
            comps = [("a", "1.0.0", "MIT", "registry+x"), ("b", "2.0.0", "MIT", "registry+x"), ("c", "3.0.0", "MIT", "registry+x")]
            dirs = {("a", "1.0.0"): t / "a", ("b", "2.0.0"): t / "b", ("c", "3.0.0"): t / "c"}
            text, distinct, missing = n.build(comps, dirs)
            self.assertEqual(distinct, 1)
            self.assertEqual([m[0] for m in missing], ["c"])
            self.assertIn("a 1.0.0, b 2.0.0", text)
            self.assertEqual(text.count("MIT text"), 1)
            self.assertIn("c 3.0.0: only the declared expression (MIT) is stated", text)

    def test_only_required_components(self):
        sbom = {"components": [{"name": "x", "version": "1", "scope": "required", "licenses": [{"expression": "MIT"}]},
                               {"name": "y", "version": "1", "scope": "excluded"}]}
        self.assertEqual([c[0] for c in n.runtime_components(sbom)], ["x"])


if __name__ == "__main__":
    unittest.main()
