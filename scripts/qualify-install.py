#!/usr/bin/env python3
"""Clean-machine qualification of a TokenScope release archive (R19, V11), standard library only.

Runs steps 1 to 8 of docs/security/independent-verification.md on the machine it is started on, from a fresh
extraction, and writes an UNATTRIBUTED DRAFT receipt. It needs no checkout: copy this one file, the archive,
its sidecars and the expected values to the machine.

    python3 qualify-install.py --archive tokenscope-linux-x86_64.tar.gz --archive-sha256 HEX \\
        --provenance tokenscope-linux-x86_64.provenance.json --expect-revision SHA \\
        --version 0.2.0 --verifier-role independent-human --out receipt-draft.md

Expected values come from the maintainer through a second channel, never from the archive's own files.
Step 9 (the three required-property declarations) is not automated; do it by hand from the checklist.

What a result means: this tool performs the checks. It cannot make a verification independent. The draft says which
role ran it, and only `independent-human` can ever be read as satisfying R19 or V11 -- and only after that person
adds their name, independence statement and an attributable signature. A run by an agent or by the maintainer is
recorded as a check, not as independent verification, whatever it finds.
"""

import argparse
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

SUPPORTED = {("linux", "x86_64"), ("darwin", "arm64")}
ROLES = ("independent-human", "maintainer", "agent")
SECRET_ENV = ("GITHUB_TOKEN", "GH_TOKEN", "CARGO_REGISTRY_TOKEN", "AWS_SECRET_ACCESS_KEY", "TOKENSCOPE_SERVE_TOKEN")


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


class Record:
    def __init__(self):
        self.rows = []

    def add(self, step, name, ok, detail):
        self.rows.append((step, name, ok, detail))
        print(f"[{'PASS' if ok else 'FAIL'}] {step} {name}: {detail}", flush=True)

    @property
    def passed(self):
        return bool(self.rows) and all(ok for _, _, ok, _ in self.rows)


def run(cmd, cwd, env):
    done = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=1800)
    return done.returncode, done.stdout + done.stderr


def environment_notes(script_dir):
    """Facts about how clean this machine is. Observations, not a certificate."""
    notes = []
    here = script_dir
    for parent in (here, *here.parents):
        if (parent / ".git").exists() or (parent / "Cargo.toml").exists():
            notes.append(f"a source checkout contains this script ({parent})")
            break
    found = [name for name in SECRET_ENV if os.environ.get(name)]
    if found:
        notes.append("development credentials are set in the environment: " + ", ".join(found))
    extra = sorted(k for k in os.environ if k.startswith("TOKENSCOPE_"))
    if extra:
        notes.append("TokenScope variables are set: " + ", ".join(extra))
    return notes


def qualify(args, workdir):
    record = Record()
    archive = Path(args.archive)
    system, machine = platform.system().lower(), platform.machine().lower()
    machine = {"amd64": "x86_64", "aarch64": "arm64"}.get(machine, machine)
    record.add("0", "platform", (system, machine) in SUPPORTED,
               f"{system} {machine}" + ("" if (system, machine) in SUPPORTED else " is not a platform this release declares"))

    # 1 identity, from values obtained separately
    if args.provenance:
        prov = json.loads(Path(args.provenance).read_text())
        subjects = {s["name"]: s["sha256"] for s in prov.get("subjects", [])}
        source = prov.get("source", {})
        record.add("1", "provenance names this archive", subjects.get(archive.name) == sha256(archive),
                   f"{archive.name} digest in the provenance {'matches' if subjects.get(archive.name) == sha256(archive) else 'differs'}")
        if args.expect_revision:
            record.add("1", "source revision", source.get("git_revision") == args.expect_revision,
                       f"provenance {source.get('git_revision')}, expected {args.expect_revision}")
        if args.expect_lock_sha256:
            record.add("1", "Cargo.lock digest", source.get("cargo_lock_sha256") == args.expect_lock_sha256,
                       f"provenance {source.get('cargo_lock_sha256')}, expected {args.expect_lock_sha256}")
        record.add("1", "provenance level", prov.get("level") == "generated, unsigned" and prov.get("attestation") is None,
                   f"level {prov.get('level')!r}; this tool does not treat it as an attestation")
    else:
        record.add("1", "provenance supplied", False, "no --provenance file; identity cannot be checked")

    # 2 checksums
    actual = sha256(archive)
    record.add("2", "archive SHA-256", actual == args.archive_sha256.lower(), f"{actual} (expected {args.archive_sha256.lower()})")
    side = Path(str(archive) + ".sha256")
    if side.exists():
        record.add("2", "archive sidecar", side.read_text().split()[:1] == [actual], f"{side.name} {'agrees' if side.read_text().split()[:1] == [actual] else 'disagrees'}")

    # 3 fresh installation
    target = workdir / "install"
    target.mkdir()
    try:
        with tarfile.open(archive) as tar:
            tar.extractall(target, filter="data")
    except (tarfile.TarError, OSError) as error:
        record.add("3", "extract", False, str(error))
        return record, {}
    roots = [p for p in target.iterdir()]
    base = roots[0] if len(roots) == 1 and roots[0].is_dir() else target
    sums = base / "SHA256SUMS"
    bad = []
    if sums.exists():
        for line in sums.read_text().splitlines():
            digest, _, name = line.partition("  ")
            member = base / name
            if not member.is_file() or sha256(member) != digest:
                bad.append(name)
        record.add("3", "SHA256SUMS inside the archive", not bad, "all listed files match" if not bad else "differ: " + ", ".join(bad))
    else:
        record.add("3", "SHA256SUMS inside the archive", False, "missing")
    binary = base / "tokenscope"
    if not binary.is_file():
        record.add("3", "binary present", False, "no tokenscope binary at the top of the archive")
        return record, {"base": str(base)}

    env = {"PATH": os.environ.get("PATH", ""), "HOME": str(workdir), "TOKENSCOPE_PROGRAM_DIR": str(base / "programs")}
    facts = {"base": str(base)}

    # 4 version
    code, out = run([str(binary), "--version"], base, env)
    version_ok = code == 0 and (not args.version or args.version in out)
    record.add("4", "version", version_ok, out.strip().splitlines()[0] if out.strip() else f"exit {code}")
    # 5 doctor
    code, out = run([str(binary), "doctor"], base, env)
    record.add("5", "doctor", code == 0 and "environment OK" in out, f"exit {code}; " + ("environment OK" if "environment OK" in out else "no 'environment OK'"))
    # 6 vulnerable, 7 corrected
    code, out = run([str(binary), "run", "--target", "demo-escrow-vulnerable", "--suite", "core", "--count", "0", "--out", str(workdir / "v")], base, env)
    ok = code == 1 and re.search(r"invariant violations 8\b", out) and re.search(r"setup errors 0\b", out)
    record.add("6", "vulnerable control", bool(ok), f"exit {code}; " + ("8 invariant violations, 0 setup errors" if ok else "expected exit 1, 8 invariant violations, 0 setup errors"))
    ident = re.search(r"cp_[0-9a-f]+", out)
    code2, out2 = run([str(binary), "run", "--target", "demo-escrow-corrected", "--suite", "core", "--count", "0", "--out", str(workdir / "c")], base, env)
    ok2 = code2 == 0 and re.search(r"invariant violations 0\b", out2) and re.search(r"setup errors 0\b", out2)
    record.add("7", "corrected control", bool(ok2), f"exit {code2}; " + ("0 invariant violations, 0 setup errors" if ok2 else "expected exit 0, 0 invariant violations, 0 setup errors"))
    # 8 report reading
    if ident:
        code3, out3 = run([str(binary), "report", ident.group(0), "--out", str(workdir / "v"), "--format", "markdown"], base, env)
        named = all(token in out3 for token in ("INV-ACCT-001", "INV-SOLV-001"))
        record.add("8", "report reading", code3 in (0, 1) and named, "the report names INV-ACCT-001 and INV-SOLV-001" if named else f"exit {code3}; required invariant IDs not found")
    else:
        record.add("8", "report reading", False, "no campaign identifier in step 6 output")
    facts["tool_version_line"] = out.strip().splitlines()[0] if out.strip() else ""
    return record, facts


def draft(args, record, notes, facts):
    lines = ["# UNATTRIBUTED DRAFT. Not a receipt.", "",
             "This file was produced by `qualify-install.py`. It becomes a receipt only when the person who ran the checks adds their name,",
             "role, an independence statement and an attributable signature or GitHub post. Until then it is a record of checks, not verification.", ""]
    role = args.verifier_role
    if role != "independent-human":
        lines += [f"**Verifier role recorded: `{role}`. This run is a check by a non-independent party and does not satisfy R19 or V11 under any result.**", ""]
    else:
        lines += ["**Verifier role recorded: `independent-human`.** The person must still state, in their own words, that they did not build the files and did not write the change under test.", ""]
    lines += [f"- Date (UTC): {args.date}", f"- Machine: {platform.system()} {platform.release()} {platform.machine()}",
              f"- Archive: `{Path(args.archive).name}`", f"- Archive SHA-256 supplied: `{args.archive_sha256}`",
              f"- Result of the automated steps 1 to 8: **{'passed' if record.passed else 'failed or incomplete'}**",
              "- Step 9 (required-property declarations): not run by this tool", "",
              "## Environment observations", ""]
    lines += [f"- {n}" for n in notes] or ["- none observed (not a proof that the machine is clean)"]
    lines += ["", "## Steps", "", "| Step | Check | Result | Detail |", "| --- | --- | --- | --- |"]
    lines += [f"| {s} | {n} | {'pass' if ok else 'FAIL'} | {d.replace('|', '/')} |" for s, n, ok, d in record.rows]
    lines += ["", "Limitations: the tool cannot show that the archive was obtained over a separate channel, that the verifier is independent,",
              "or that the machine had no earlier build. Record how the files were obtained and any deviations by hand."]
    return "\n".join(lines) + "\n"


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--archive", required=True)
    p.add_argument("--archive-sha256", required=True, help="from the maintainer, through a second channel")
    p.add_argument("--provenance")
    p.add_argument("--expect-revision")
    p.add_argument("--expect-lock-sha256")
    p.add_argument("--version")
    p.add_argument("--verifier-role", required=True, choices=ROLES)
    p.add_argument("--date", default=__import__("datetime").datetime.now(__import__("datetime").timezone.utc).strftime("%Y-%m-%d"))
    p.add_argument("--out", required=True, help="where to write the unattributed draft receipt")
    args = p.parse_args(argv)
    if not re.fullmatch(r"[0-9a-fA-F]{64}", args.archive_sha256):
        p.error("--archive-sha256 must be 64 hexadecimal characters")
    if not Path(args.archive).is_file():
        p.error(f"no such archive: {args.archive}")
    with tempfile.TemporaryDirectory() as temp:
        record, facts = qualify(args, Path(temp))
    notes = environment_notes(Path(__file__).resolve().parent)
    Path(args.out).write_text(draft(args, record, notes, facts))
    print(f"draft written to {args.out}: {'passed' if record.passed else 'failed or incomplete'}; role {args.verifier_role}")
    return 0 if record.passed else 1


if __name__ == "__main__":
    sys.exit(main())
