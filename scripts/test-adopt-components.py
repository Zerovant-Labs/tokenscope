#!/usr/bin/env python3
"""adopt-components.py: the parts that decide correctness, on synthetic text. The cargo step is exercised by a real adoption."""

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("adopt", HERE / "adopt-components.py")
adopt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(adopt)
A, B, C = "a" * 40, "b" * 40, "c" * 40


def lock(framework_revs, scan_revs):
    out = ""
    for i, rev in enumerate(framework_revs):
        out += f'[[package]]\nname = "tokenscope-model{i}"\nversion = "0.1.0"\nsource = "git+{adopt.FRAMEWORK}?rev={rev}#{rev}"\n\n'
    for rev in scan_revs:
        out += f'[[package]]\nname = "tokenscope-scan"\nversion = "0.1.0"\nsource = "git+{adopt.SCAN}?rev={rev}#{rev}"\n\n'
    return out + '[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n'


class Adopt(unittest.TestCase):
    def test_every_git_dependency_is_rewritten_and_nothing_else(self):
        text = (f'[dependencies]\nserde = "1"\n'
                f'tokenscope-core = {{ git = "{adopt.FRAMEWORK}", rev = "{A}" }}\n'
                f'tokenscope-scan = {{ git = "{adopt.SCAN}", rev = "{A}" }}\n'
                f'other = {{ git = "https://example.invalid/x.git", rev = "{A}" }}\n')
        new, n = adopt.rewrite_manifest(text, B, C)
        self.assertEqual(n, 2)
        self.assertIn(f'{adopt.FRAMEWORK}", rev = "{B}"', new)
        self.assertIn(f'{adopt.SCAN}", rev = "{C}"', new)
        self.assertIn(f'example.invalid/x.git", rev = "{A}"', new)

    def test_a_manifest_with_no_matching_dependency_changes_nothing(self):
        self.assertEqual(adopt.rewrite_manifest('[dependencies]\nserde = "1"\n', B, C), ('[dependencies]\nserde = "1"\n', 0))

    def test_set_in_section_touches_only_that_section(self):
        text = f'[framework]\nrev = "{A}"\n\n[scan]\nrev = "{A}"\n\n[fixtures]\nrev = "{A}"\n'
        new = adopt.set_in_section(text, "scan", "rev", B)
        self.assertEqual(new, f'[framework]\nrev = "{A}"\n\n[scan]\nrev = "{B}"\n\n[fixtures]\nrev = "{A}"\n')

    def test_a_missing_or_duplicated_key_is_refused(self):
        with self.assertRaises(SystemExit):
            adopt.set_in_section('[scan]\nurl = "x"\n', "scan", "rev", B)
        with self.assertRaises(SystemExit):
            adopt.set_in_section(f'[scan]\nrev = "{A}"\nrev = "{A}"\n', "scan", "rev", B)

    def test_the_lock_must_hold_exactly_the_new_revisions(self):
        self.assertEqual(adopt.check_lock(lock([B, B], [C]), B, C, {A}), [])
        two_copies = adopt.check_lock(lock([A, B], [C]), B, C, {A})
        self.assertTrue(any("Framework revisions" in p for p in two_copies), two_copies)
        self.assertTrue(any("still appears" in p for p in two_copies), two_copies)
        self.assertTrue(any("Scan revisions" in p for p in adopt.check_lock(lock([B], [A, C]), B, C, set())))
        self.assertTrue(any("Scan revisions" in p for p in adopt.check_lock(lock([B], []), B, C, set())))

    def test_a_lock_entry_whose_declared_and_locked_revisions_differ_is_refused(self):
        bad = lock([B], [C]).replace(f"?rev={B}#{B}", f"?rev={B}#{A}", 1)
        with self.assertRaises(SystemExit):
            adopt.lock_identities(bad)

    def test_the_real_lock_holds_one_framework_and_one_scan_revision(self):
        text = (HERE.parent / "Cargo.lock").read_text()
        revs = adopt.lock_identities(text)
        self.assertEqual(len(revs["framework"]), 1, revs)
        self.assertEqual(len(revs["scan"]), 1, revs)

    def test_bad_arguments_and_a_wrong_checkout_are_refused(self):
        with tempfile.TemporaryDirectory() as temp:
            for args in (["--framework", "abc", "--scan", C, "--framework-checkout", temp],
                         ["--framework", A, "--scan", C, "--framework-checkout", temp]):
                done = subprocess.run([sys.executable, str(HERE / "adopt-components.py"), *args], capture_output=True, text=True)
                self.assertNotEqual(done.returncode, 0)
            self.assertIn("refused", done.stderr)


if __name__ == "__main__":
    unittest.main()
