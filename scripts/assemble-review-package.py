#!/usr/bin/env python3
"""Assemble the O23 professional-review package for a qualified reviewer. Standard library only.

    assemble-review-package.py OUTDIR [--drafts DIR]

Copies the files listed in `docs/security/o23-review-package.md` (from the committed tree, so the bytes are exactly the
commit's) into OUTDIR/repository/, optionally copies the private drafts into OUTDIR/drafts/, writes a README that states
what the package is not, and pins everything with an evidence manifest (see check-evidence-bundle.py) for the commit.

OUTDIR must be outside this repository, because the drafts are confidential. It must be new or empty. The package asks
for a professional review. It records no approval, and nothing here is legal advice.
"""

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIST = ROOT / "docs/security/o23-review-package.md"
README = """# O23 professional-review package

Assembled from commit {commit} by scripts/assemble-review-package.py.

This package asks a qualified legal and privacy reviewer to review TokenScope's service terms, assessment agreement and privacy
notice requirements. **It records no approval and is not legal advice.** The policy in repository/docs/decisions/o23-operating-policy.md
was approved by the owner on 2026-12-18 as an operating policy only (gate A). Gate B, this review, is open and blocks real customer
activation. The drafts, if present, are unreviewed working drafts. Verify the files against evidence-manifest.json.
Open questions for the reviewer are in repository/docs/security/o23-review-package.md.
"""


def git(*args):
    done = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True)
    if done.returncode:
        raise SystemExit(f"git {' '.join(args)} failed: {done.stderr.decode().strip()}")
    return done.stdout


def listed_files():
    text = LIST.read_text()
    section = text.split("## Files in the package", 1)[1].split("\n## ", 1)[0]
    return sorted(set(re.findall(r"`([A-Za-z0-9_./-]+\.(?:md|toml|json|yaml|py))`", section)))


def main(argv):
    args = [a for a in argv[1:] if not a.startswith("--")]
    if len(args) < 1 or (len(argv) > 2 and "--drafts" in argv and len(args) != 2):
        print(__doc__, file=sys.stderr)
        return 2
    out = Path(args[0]).resolve()
    drafts = Path(argv[argv.index("--drafts") + 1]).resolve() if "--drafts" in argv else None
    if out == ROOT or ROOT in out.parents:
        raise SystemExit("refused: the package must be outside the repository (it may hold confidential drafts)")
    if out.exists() and any(out.iterdir()):
        raise SystemExit("refused: the output directory is not empty")
    if drafts and (drafts == ROOT or ROOT in drafts.parents):
        raise SystemExit("refused: private drafts are never read from inside the repository")
    status = git("status", "--porcelain", "--untracked-files=no").decode()
    if status.strip():
        raise SystemExit("refused: tracked files have uncommitted changes; the package must match a commit")
    commit = git("rev-parse", "HEAD").decode().strip()
    names = listed_files()
    if not names:
        raise SystemExit("refused: the package list is empty")
    out.mkdir(parents=True, exist_ok=True)
    for name in names:
        target = out / "repository" / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(git("show", f"{commit}:{name}"))
    if drafts:
        shutil.copytree(drafts, out / "drafts", ignore=shutil.ignore_patterns(".git", "*.swp"))
    (out / "README.md").write_text(README.format(commit=commit))
    done = subprocess.run([sys.executable, str(ROOT / "scripts/check-evidence-bundle.py"), "create", str(out), "--revision", commit,
                           "--note", "O23 professional-review package"], capture_output=True, text=True)
    print(done.stdout.strip() or done.stderr.strip())
    print(f"package at {out}: {len(names)} repository files" + (", with private drafts" if drafts else ", no drafts") + f", commit {commit}")
    return done.returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv))
