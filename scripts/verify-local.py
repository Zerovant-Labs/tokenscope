#!/usr/bin/env python3
"""One local verification command. Run it before pushing, then push once.

  verify-local.py [fast]   only what the changed files can affect (the default)
  verify-local.py full     the whole local suite
  verify-local.py install-hook | uninstall-hook   an optional pre-push hook (never installed automatically)

Changed files are everything that differs from the merge base with origin/main, plus staged,
unstaged and untracked files. Nothing here replaces the hosted gate or the private verification: a
local result never satisfies a protected check, and it is not recorded anywhere. Tools already
installed are reused; nothing is installed.
"""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
os.chdir(ROOT)
ENV = {**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "CARGO_TERM_COLOR": "never"}
HOOK_MARK = "# tokenscope verify-local pre-push"
CODE_DIRS = ("crates/", "scripts/", "integration/", ".github/", ".cargo/", "examples/", "fixtures/",
             "tests/", "programs/", "demo/", "fuzz/")

ran, failed, skipped = [], [], []


def out(*cmd):
    return subprocess.run(cmd, cwd=ROOT, text=True, capture_output=True, env=ENV)


def changed_files():
    base = None
    for ref in ("origin/main", "main"):
        r = out("git", "merge-base", "HEAD", ref)
        if r.returncode == 0:
            base = r.stdout.strip()
            break
    names = set()
    if base:
        names |= set(out("git", "diff", "--name-only", "--no-renames", base).stdout.split())
    names |= set(out("git", "diff", "--name-only", "--no-renames", "--cached").stdout.split())
    names |= set(out("git", "ls-files", "-o", "--exclude-standard").stdout.split())
    return sorted(n for n in names if "__pycache__" not in n and (ROOT / n).exists())


def run(label, *cmd):
    print(f"\n== {label}\n   $ {' '.join(cmd)}", flush=True)
    r = subprocess.run(cmd, cwd=ROOT, env=ENV)
    (ran if r.returncode == 0 else failed).append(label)
    return r.returncode == 0


def skip(label, why):
    print(f"\n== {label}: skipped ({why})")
    skipped.append(f"{label} ({why})")


def workspace_graph():
    r = out("cargo", "metadata", "--no-deps", "--format-version", "1", "--offline")
    if r.returncode != 0:
        return None
    meta = json.loads(r.stdout)
    names = {p["name"] for p in meta["packages"]}
    dirs = {Path(p["manifest_path"]).parent.relative_to(ROOT).as_posix(): p["name"] for p in meta["packages"]}
    deps = {p["name"]: {d["name"] for d in p["dependencies"] if d["name"] in names} for p in meta["packages"]}
    return dirs, deps


def affected_crates(files):
    graph = workspace_graph()
    if graph is None:
        return None
    dirs, deps = graph
    hit = {name for d, name in dirs.items() for f in files if f == d or f.startswith(d + "/")}
    grew = True
    while grew:
        grew = False
        for name, ds in deps.items():
            if name not in hit and ds & hit:
                hit.add(name)
                grew = True
    return sorted(hit)


def is_doc(path):
    return path.endswith(".md") and not path.startswith(CODE_DIRS)


def check(files, full):
    code = [f for f in files if not is_doc(f)]
    docs = [f for f in files if is_doc(f)]
    if not files and not full:
        print("nothing changed against origin/main")
        return
    if docs and any(f.startswith("docs/planning/") for f in docs) or full:
        run("planning register", sys.executable, "-B", "scripts/check-dispositions.py")
    if not code and not full:
        print("\ndocumentation only: the hosted gate needs no more than the classification")
        return
    py = [f for f in code if f.startswith("scripts/") and f.endswith(".py")]
    tests = set()
    for f in py:
        name = PurePosixPath(f).name
        t = f"scripts/test-{name}" if not name.startswith("test-") else f
        if (ROOT / t).exists():
            tests.add(t)
    if full:
        tests = {str(p.relative_to(ROOT)) for p in (ROOT / "scripts").glob("test-*.py")}
    for t in sorted(tests):
        run(f"script test {t}", sys.executable, "-B", t)
    if full or any(f in ("Cargo.lock", "integration/components.toml") for f in code):
        run("component pin metadata", sys.executable, "-B", "scripts/bootstrap-components.py", "--verify-metadata")
        run("dependency review", sys.executable, "-B", "scripts/check-dependency-review.py", "--strict")
    if any(f.startswith(".github/") for f in code):
        if shutil.which("actionlint"):
            run("workflow lint", "actionlint", "-ignore", "shellcheck reported issue.+:info:", *sorted(str(p) for p in (ROOT / ".github/workflows").glob("*.yml")))
        else:
            skip("workflow lint", "actionlint is not installed")
    rust = full or any(f.endswith((".rs", "Cargo.toml", "Cargo.lock")) for f in code)
    if rust:
        if not shutil.which("cargo"):
            skip("rust checks", "cargo is not installed")
        else:
            crates = None if full else affected_crates(code)
            run("format", "cargo", "fmt", "--all", "--check")
            if crates is None and not full:
                skip("affected crates", "workspace metadata unavailable; running the workspace")
            scope = ["--workspace"] if (full or not crates) else [a for c in crates for a in ("-p", c)]
            run("clippy", "cargo", "clippy", "--locked", *scope, "--all-targets", "--", "-D", "warnings")
            run("tests", "cargo", "test", "--locked", *scope)
            if crates:
                print(f"   affected crates: {', '.join(crates)}")


def hook_path():
    r = out("git", "rev-parse", "--git-path", "hooks/pre-push")
    return Path(r.stdout.strip()) if r.returncode == 0 else None


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "fast"
    if mode in ("install-hook", "uninstall-hook"):
        path = hook_path()
        if path is None:
            sys.exit("not a git checkout")
        path = path if path.is_absolute() else ROOT / path
        if mode == "install-hook":
            if path.exists() and HOOK_MARK not in path.read_text():
                sys.exit(f"{path} already exists and is not ours; not overwriting it")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(f"#!/bin/sh\n{HOOK_MARK}\nexec python3 -B scripts/verify-local.py fast\n")
            path.chmod(0o755)
            print(f"installed {path}; remove it with: python3 scripts/verify-local.py uninstall-hook")
        elif path.exists() and HOOK_MARK in path.read_text():
            path.unlink()
            print(f"removed {path}")
        else:
            print("no hook of ours is installed")
        return
    if mode not in ("fast", "full"):
        sys.exit(__doc__)
    check(changed_files(), mode == "full")
    print("\n--")
    for label in ran:
        print(f"ok      {label}")
    for label in skipped:
        print(f"skipped {label}")
    for label in failed:
        print(f"FAILED  {label}")
    print("This local result does not satisfy the hosted gate or the private verification.")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
