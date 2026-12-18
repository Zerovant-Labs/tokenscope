#!/usr/bin/env python3
import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("rf", Path(__file__).with_name("release-rustflags.py"))
rf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rf)


class Flags(unittest.TestCase):
    def test_layout_independent_and_specific_last(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            (t / "h/.cargo/registry/src/index.crates.io-abc").mkdir(parents=True)
            (t / "h/.cargo/git/checkouts/tokenscope-framework-8b658bc67fcfd552/2db6f7b").mkdir(parents=True)
            (t / "h/.cargo/git/checkouts/other-1234567890abcdef/aaaaaaa").mkdir(parents=True)
            out = rf.flags(root=t / "h/work/repo", home=t / "h", sysroot=str(t / "sr")).split()
            maps = [f.split("=", 2)[1:] for f in out]
            dst = [m[1] for m in maps]
            self.assertEqual(dst[0], "/home/builder")
            self.assertEqual(dst[-1], "/src")
            self.assertIn("/deps/tokenscope-framework", dst)
            self.assertNotIn("/deps/other", dst)  # only our private components are renamed
            self.assertLess(dst.index("/home/builder"), dst.index("/cargo/registry"))
            self.assertLess(dst.index("/cargo/git"), dst.index("/deps/tokenscope-framework"))
            self.assertTrue(all(str(t) not in d for d in dst))

    def test_same_output_for_different_users(self):
        outs = set()
        for user in ("alice", "bob"):
            with tempfile.TemporaryDirectory() as t:
                h = Path(t) / user
                (h / ".cargo/registry/src/x-1").mkdir(parents=True)
                outs.add(tuple(f.split("=", 2)[2] for f in rf.flags(root=h / "r", home=h, sysroot="/s").split()))
        self.assertEqual(len(outs), 1)


    def test_leaks_ignore_only_the_platform_tools_tree(self):
        home, root = Path("/home/runner"), Path("/home/runner/work/tokenscope-integration/tokenscope-integration/product")
        ok = b"x /home/runner/work/platform-tools/platform-tools/out/rust/library/core/src/a.rs y"
        self.assertEqual(rf.leaks(ok, home, root), [])
        self.assertEqual(rf.leaks(b"/home/runner/.cargo/registry/src/x", home, root), ["/home/runner"])
        self.assertIn(str(root), rf.leaks(ok + b" " + root.as_posix().encode() + b"/src/main.rs", home, root))
        self.assertEqual(rf.leaks(ok + b" /home/runner/work/other", home, root), ["/home/runner"])


if __name__ == "__main__":
    unittest.main()
