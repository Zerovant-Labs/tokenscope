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
            text, distinct, missing = n.build(comps, {k: {'dir': v, 'license_file': None, 'repository': None} for k, v in dirs.items()})
            self.assertEqual(distinct, 1)
            self.assertEqual([m["name"] for m in missing], ["c"])
            self.assertIn("a 1.0.0, b 2.0.0", text)
            self.assertEqual(text.count("MIT text"), 1)
            self.assertIn("c 3.0.0 [MIT]: no licence or notice file in the crate source", text)

    def test_only_required_components(self):
        sbom = {"components": [{"name": "x", "version": "1", "scope": "required", "licenses": [{"expression": "MIT"}]},
                               {"name": "y", "version": "1", "scope": "excluded"}]}
        self.assertEqual([c[0] for c in n.runtime_components(sbom)], ["x"])

    def test_declared_license_shapes(self):
        self.assertEqual(n.declared_license({"licenses": [{"expression": "MIT"}]}), "MIT")
        self.assertEqual(n.declared_license({"licenses": [{"license": {"name": "MIT/Apache-2.0"}}]}), "MIT/Apache-2.0")
        self.assertEqual(n.declared_license({"licenses": [{"license": {"id": "ISC"}}]}), "ISC")
        self.assertEqual(n.declared_license({}), "NOASSERTION")

    def test_license_file_path_and_directory_level(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            (t / "x").mkdir()
            (t / "x" / "terms.txt").write_text("custom terms\n")
            (t / "y" / "LICENSES").mkdir(parents=True)
            (t / "y" / "LICENSES" / "MIT.txt").write_text("mit\n")
            (t / "y" / "LICENSES" / "build.rs").write_text("fn main() {}")
            x = n.package_files({"dir": t / "x", "license_file": "terms.txt"})
            y = n.package_files({"dir": t / "y", "license_file": None})
            self.assertEqual([f.name for f in x], ["terms.txt"])
            self.assertEqual([f.name for f in y], ["MIT.txt"])

    def test_git_checkout_ancestor_licence(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            (t / "root" / "crates" / "c").mkdir(parents=True)
            (t / "root" / "LICENSE").write_text("root licence\n")
            (t / "root" / ".cargo-ok").write_text("")
            self.assertEqual([f.name for f in n.checkout_files({"dir": t / "root" / "crates" / "c"})], ["LICENSE"])

    def test_upstream_uses_the_commit_in_the_package_and_never_guesses(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            (t / "crate").mkdir()
            (t / "crate" / ".cargo_vcs_info.json").write_text('{"git": {"sha1": "' + "a" * 40 + '"}, "path_in_vcs": "sub/c"}')
            asked = []

            def api(path):
                asked.append(path)
                if path.endswith("contents?ref=" + "a" * 40):
                    return [{"type": "file", "name": "LICENSE", "download_url": "https://raw.githubusercontent.com/o/r/x/LICENSE"},
                            {"type": "file", "name": "evil.rs", "download_url": "https://raw.githubusercontent.com/o/r/x/evil.rs"}]
                return []

            info = {"dir": t / "crate", "license_file": None, "repository": "https://github.com/o/r"}
            files, why = n.upstream_files(info, api, lambda url: "UP TEXT\n")
            self.assertEqual([(f[0], f[1]) for f in files], [("LICENSE", "UP TEXT\n")])
            self.assertIn("o/r@aaaaaaaaaaaa", files[0][2])
            self.assertEqual(asked[:2], ["repos/o/r/contents/sub/c?ref=" + "a" * 40, "repos/o/r/contents/sub?ref=" + "a" * 40])
            none, why = n.upstream_files({"dir": t, "license_file": None, "repository": "https://github.com/o/r"}, api, lambda u: "")
            self.assertEqual(none, [])
            self.assertIn("no .cargo_vcs_info.json", why)
            other, why = n.upstream_files({"dir": t / "crate", "license_file": None, "repository": "https://example.com/o/r"}, api, lambda u: "")
            self.assertEqual(other, [])

    def test_build_resolves_through_upstream_and_lists_the_rest(self):
        with tempfile.TemporaryDirectory() as t:
            t = Path(t)
            for name in ("a", "b"):
                (t / name).mkdir()
            (t / "a" / ".cargo_vcs_info.json").write_text('{"git": {"sha1": "' + "b" * 40 + '"}, "path_in_vcs": ""}')
            infos = {("a", "1"): {"dir": t / "a", "license_file": None, "repository": "https://github.com/o/r"},
                     ("b", "1"): {"dir": t / "b", "license_file": None, "repository": None}}
            comps = [("a", "1", "MIT", "registry+x"), ("b", "1", "MIT", "registry+x")]
            api = lambda path: [{"type": "file", "name": "LICENSE", "download_url": "https://raw.githubusercontent.com/o/r/x/LICENSE"}]
            text, distinct, unresolved = n.build(comps, infos, True, api, lambda url: "UP\n")
            self.assertEqual(distinct, 1)
            self.assertEqual([u["name"] for u in unresolved], ["b"])
            self.assertIn("upstream o/r@bbbbbbbbbbbb", text)
            offline, _, unresolved2 = n.build(comps, infos, False, api, lambda url: "UP\n")
            self.assertEqual(len(unresolved2), 2)


    def test_license_file_only_is_not_an_spdx_claim_and_investigation_is_recorded(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / "LICENSE").write_text("Apache text")
            infos = {("m", "1"): {"dir": d, "license_file": "LICENSE", "repository": None}, ("u", "2"): {"dir": d / "none", "license_file": None, "repository": None}}
            (d / "none").mkdir()
            comps = [("m", "1", "NOASSERTION", "registry+x"), ("u", "2", "MIT", "registry+x")]
            text, _, unresolved = n.build(comps, infos, investigation={"u 2": "no commit recorded"})
        self.assertIn("m 1  [no SPDX expression declared; license-file: LICENSE]", text)
        self.assertEqual([u["name"] for u in unresolved], ["u"])
        self.assertIn("investigated: no commit recorded", text)


if __name__ == "__main__":
    unittest.main()
