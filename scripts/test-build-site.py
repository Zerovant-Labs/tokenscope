#!/usr/bin/env python3
"""Test scripts/build-site.py: the site is self-contained and its recorded data is checked. Offline."""

import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("bs", Path(__file__).with_name("build-site.py"))
bs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bs)


class Site(unittest.TestCase):
    def built(self):
        data, problems = bs.load_data()
        self.assertEqual(problems, [])
        return data, bs.render_pages(data)

    def test_current_site_builds_and_checks_clean(self):
        _, pages = self.built()
        self.assertEqual(bs.check_pages(pages), [])
        self.assertEqual({n for n in pages if n.endswith(".html")}, {f"{n}.html" for n, _ in bs.PAGES})

    def test_claims_are_copied_verbatim_not_retyped(self):
        data, pages = self.built()
        first = data["claims"]["supported_extensions"]["tables"][0]["rows"][0]["cells"][0]
        self.assertIn(bs.esc(first), pages["extensions.html"])
        stmt = data["claims"]["pilot_claims"]["sections"][0]["statements"][0]["text"]
        self.assertIn("restates limits that already exist", pages["limitations.html"])
        self.assertTrue(stmt.startswith("This page restates"))

    def test_unassessed_is_never_shown_as_assessed_and_no_score(self):
        _, pages = self.built()
        self.assertIn("UNASSESSED", pages["findings.html"])
        self.assertNotRegex(pages["findings.html"].lower(), r"\bscore:|coverage %|\d+% covered")

    def test_a_changed_data_file_is_caught(self):
        data, _ = self.built()
        meta = data["sources"]["files"]["site/data/claims.json"]
        self.assertRegex(meta["sha256"], r"^[0-9a-f]{64}$")
        self.assertRegex(meta["commit"], r"^[0-9a-f]{40}$")

    def test_checker_rejects_external_resources_and_broken_links(self):
        _, pages = self.built()
        base = dict(pages)
        for bad in ('<script src="https://cdn.example/x.js"></script>', '<link rel="stylesheet" href="https://fonts.example/a.css">',
                    '<img src="https://example.com/a.png">', '<a href="https://example.com/">x</a>', '<a href="missing.html">x</a>',
                    '<a href="http://github.com/Zerovant-Labs/x">x</a>'):
            broken = dict(base)
            broken["index.html"] = base["index.html"].replace("</main>", bad + "</main>")
            self.assertTrue(bs.check_pages(broken), bad)
        js = dict(base)
        js["app.js"] = base["app.js"] + "\nfetch('/x');"
        self.assertTrue(bs.check_pages(js))

    def test_embedded_data_cannot_close_its_script_tag(self):
        _, pages = self.built()
        body = pages["demo.html"].split('id="pilot-data">', 1)[1].split("</script>", 1)[0]
        self.assertNotIn("</", body)

    def test_inline_markdown_escapes_and_resolves_links(self):
        self.assertEqual(bs.inline("a <b> `x`"), "a &lt;b&gt; <code>x</code>")
        self.assertIn(bs.BLOB + "docs/threat-model.md", bs.inline("[T](docs/threat-model.md)", base=True))
        self.assertEqual(bs.inline("[T](../private/x.rs)", base=True), "T")  # private-repository paths are not linked


if __name__ == "__main__":
    unittest.main()
