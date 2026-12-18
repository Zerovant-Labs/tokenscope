#!/usr/bin/env python3
import importlib.util
import io
import json
import tarfile
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("cb", Path(__file__).with_name("check-binary-distribution.py"))
cb = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cb)


def make_archive(path, members):
    with tarfile.open(path, "w:gz") as tar:
        for name, data in members.items():
            info = tarfile.TarInfo(name)
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))


GOOD = {"tokenscope/tokenscope": b"\x00binary\x00", "tokenscope/LICENSE": b"Apache", "tokenscope/SHA256SUMS": b"x",
        "tokenscope/programs/demo_hook.so": b"so"}


class Distribution(unittest.TestCase):
    def archive(self, members):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        p = Path(t.name) / "a.tar.gz"
        make_archive(p, members)
        return p

    def test_source_files_fail(self):
        p = self.archive({**GOOD, "tokenscope/src/lib.rs": b"fn main(){}", "tokenscope/Cargo.toml": b"x"})
        fail, _, _ = cb.check_archive(p, set())
        self.assertEqual(len([f for f in fail if "unexpected member" in f]), 2)

    def test_clean_archive_passes(self):
        fail, review, info = cb.check_archive(self.archive(GOOD), set())
        self.assertEqual((fail, review, info), ([], [], []))

    def test_builder_home_fails_other_home_is_review_runner_ignored(self):
        data = b"a /Users/maintainer/.cargo/x b /Users/someoneelse/y c /home/runner/work/z"
        p = self.archive({**GOOD, "tokenscope/tokenscope": data})
        fail, review, _ = cb.check_archive(p, {"maintainer"})
        self.assertEqual(len(fail), 1)
        self.assertIn("builder's home", fail[0])
        self.assertEqual(len(review), 1)
        self.assertIn("someoneelse", review[0])

    def test_private_component_paths_are_listed(self):
        data = b"x checkouts/tokenscope-framework-8b658bc67fcfd552/2db6f7b/crates/a.rs"
        _, _, info = cb.check_archive(self.archive({**GOOD, "tokenscope/tokenscope": data}), set())
        self.assertEqual(len(info), 1)
        self.assertIn("tokenscope-framework@2db6f7b", info[0])

    def test_accepted_third_party_home_is_info_and_remapped_private_paths_are_listed(self):
        data = b"/Users/vendor/x /deps/tokenscope-scan/crates/a.rs"
        fail, review, info = cb.check_archive(self.archive({**GOOD, "tokenscope/tokenscope": data}), set(), {"vendor": "upstream memo.so"})
        self.assertEqual((fail, review), ([], []))
        self.assertTrue(any("accepted: upstream memo.so" in i for i in info))
        self.assertTrue(any("tokenscope-scan" in i for i in info))

    def test_licence_policy(self):
        comps = [("a", "1", "MIT OR Apache-2.0"), ("b", "1", "GPL-3.0-only"), ("c", "1", "GPL-2.0 OR MIT"), ("d", "1", "MPL-2.0"),
                 ("e", "1", "MIT OR MPL-2.0"), ("f", "1", "NOASSERTION"), ("g", "1", "LGPL-2.1/MIT")]
        fail, review = cb.licence_findings(comps)
        self.assertEqual([f.split()[0] for f in fail], ["b"])
        self.assertEqual(sorted(r.split()[0] for r in review), ["d", "f"])


if __name__ == "__main__":
    unittest.main()
