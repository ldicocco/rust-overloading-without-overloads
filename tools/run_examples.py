#!/usr/bin/env python3
"""Verify every program of the book *Overloading Without Overloads*.

Three kinds of artifacts are checked:

Rust examples (code/examples/*.rs, code/crates/*/examples/*.rs and, for the
chapters about crates.io libraries, code/ecosystem/examples/*.rs)
    carry a directive on one of their first lines:
        // harness: run [timeout=SECONDS] [args="..."]   must exit with code 0
        // harness: build-only                            only compiled
    They must compile without a single warning. The standard output of every
    `run` example is compared with the snapshot in code/output/<name>.txt, which
    the book includes. `--bless` rewrites the snapshots from the current output.
    The examples of the crate `tupled` (code/tupled/examples/*.rs) are published
    with it, so they carry no directive: they are all `run`, their snapshots are
    named tupled_<name>.txt, and those that need the feature `nightly` are left
    to code/commands/.

Commands (code/commands/*.sh)
    are shell scripts whose standard output the book shows. Line 1 says
        # harness: command [needs=TOOLCHAIN]
    They run in code/tupled with `sh`, must exit with code 0, and are compared
    with code/output/<name>.txt. With `needs=nightly` the command is skipped,
    with a notice, where rustup has no such toolchain.

Rust programs that must NOT compile (code/compile_fail/*.rs)
    carry the error codes they must produce:
        // harness: compile-fail E0277 [E0283 ...] [edition=2021] [extern=mini_axum,...]
    or, for diagnostics that have no error code (many lifetime errors: "lifetime
    may not live long enough", "implementation of `Fn` is not general enough",
    or a lint made an error with #![deny(...)]), a quoted text the output must
    contain:
        // harness: compile-fail "lifetime may not live long enough"
    Codes and texts can be mixed. They are compiled with rustc on their own, as a
    library, with the edition of the workspace (2024) unless `edition=` says
    otherwise; `extern=` lists the workspace libraries (crate names, comma
    separated) the program may use, which are built first and passed to rustc
    with --extern. `workspace=ecosystem` takes them from the workspace
    code/ecosystem (its library and its dependencies) instead of the main one.
    `features=alloc,macros` links the crate `tupled` built with these features
    only (`features=none`: without any). `target=thumbv6m-none-eabi` compiles
    for another target; the program is skipped, with a notice, where rustup has
    not installed it. `cfg=NAME` sets a `#[cfg(NAME)]`.
    The diagnostics are compared with
    code/compile_fail/<name>.stderr (included by the book). `--bless` rewrites
    those files. `--codes-only` checks only the codes and texts. Diagnostics are
    made machine-independent: paths into the local copy of the standard
    library's source are written as rustc's /rustc/<commit-hash>/library/... ,
    paths into Cargo's registry as $CARGO_REGISTRY/<crate>-<version>/... ,
    paths into this repository are relative to code/, and the name of the file
    that rustc writes very long type names to is replaced by a fixed one.

Usage:
    tools/run_examples.py                  # every example and compile-fail program
    tools/run_examples.py --only ch07      # only artifacts of chapter 7
    tools/run_examples.py --rust           # only the runnable examples
    tools/run_examples.py --compile-fail   # only the programs that must be rejected
    tools/run_examples.py --tests          # also run `cargo test` for every package
                                           # (the libraries in code/crates included)
    tools/run_examples.py --only ch07 --bless
    tools/run_examples.py --only ch08_body_not_last --show   # print its diagnostics

Honours CARGO_TARGET_DIR.
"""

from __future__ import annotations

import argparse
import functools
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile
import time
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "code"
OUTPUT = RUST / "output"
COMPILE_FAIL = RUST / "compile_fail"
# The programs that use crates from crates.io: a workspace of its own, so that
# the main one has no dependencies.
ECOSYSTEM = RUST / "ecosystem"
# The crate that Part VII prepares for crates.io, also a workspace of its own.
TUPLED = RUST / "tupled"
COMMANDS = RUST / "commands"
WORKSPACES = {"main": RUST, "ecosystem": ECOSYSTEM, "tupled": TUPLED}
HARNESS_RE = re.compile(r"^\s*(?://|#)\s*harness:\s*(\S+)(.*)$")
ERROR_CODE_RE = re.compile(r"E\d{4}")


def default_edition() -> str:
    cargo = tomllib.loads((RUST / "Cargo.toml").read_text())
    edition = cargo["package"]["edition"]
    if isinstance(edition, dict):  # `edition.workspace = true`
        edition = cargo["workspace"]["package"]["edition"]
    return str(edition)


@dataclass
class Program:
    name: str
    package: str
    mode: str          # run | build-only
    opts: dict = field(default_factory=dict)
    path: Path = Path()
    root_package: bool = False
    workspace: Path = RUST
    snapshot: str = ""  # the name of the snapshot, if it is not `name`


@dataclass
class Result:
    kind: str
    name: str
    ok: bool
    detail: str = ""
    seconds: float = 0.0


def parse_directive(path: Path) -> tuple[str, list[str], dict] | None:
    try:
        head = path.read_text().splitlines()[:5]
    except OSError:
        return None
    for line in head:
        m = HARNESS_RE.match(line)
        if m:
            words, opts = [], {}
            for tok in shlex.split(m.group(2)):
                if "=" in tok:
                    k, v = tok.split("=", 1)
                    opts[k] = v
                else:
                    words.append(tok)
            return m.group(1), words, opts
    return None


def package_name(crate_dir: Path) -> str:
    return tomllib.loads((crate_dir / "Cargo.toml").read_text())["package"]["name"]


def discover_rust() -> list[Program]:
    progs: list[Program] = []
    dirs = [(ws / "examples", package_name(ws), True, ws)
            for ws in WORKSPACES.values() if ws != TUPLED]
    crates = RUST / "crates"
    if crates.is_dir():
        for crate in sorted(crates.iterdir()):
            if (crate / "Cargo.toml").exists() and (crate / "examples").is_dir():
                dirs.append((crate / "examples", package_name(crate), False, RUST))
    for ex_dir, pkg, is_root, workspace in dirs:
        if not ex_dir.is_dir():
            continue
        for p in sorted(ex_dir.iterdir()):
            src = p / "main.rs" if p.is_dir() else p
            if src.suffix != ".rs" or not src.exists():
                continue
            d = parse_directive(src)
            name = p.stem if p.is_file() else p.name
            if d is None:
                print(f"warning: {src.relative_to(ROOT)} has no harness directive; skipped")
                continue
            progs.append(Program(name, pkg, d[0], d[2], src, is_root, workspace))
    needs_nightly = {
        ex["name"]
        for ex in tomllib.loads((TUPLED / "Cargo.toml").read_text())["example"]
        if "nightly" in ex.get("required-features", [])
    }
    progs += [
        Program(p.stem, "tupled", "run", {}, p, True, TUPLED, f"tupled_{p.stem}")
        for p in sorted((TUPLED / "examples").glob("*.rs"))
        if p.stem not in needs_nightly
    ]
    return progs


def cargo_env() -> dict:
    env = dict(os.environ)
    env.setdefault("CARGO_TERM_COLOR", "never")
    return env


def run_rust(prog: Program, bless: bool) -> Result:
    t0 = time.time()
    pkg_args = [] if prog.root_package else ["-p", prog.package]
    if prog.mode == "build-only":
        cmd = ["cargo", "build", "-q", *pkg_args, "--example", prog.name]
        res = subprocess.run(cmd, cwd=prog.workspace, capture_output=True, text=True, env=cargo_env())
        ok = res.returncode == 0
        return Result("rust", prog.name, ok, "" if ok else res.stderr[-3000:], time.time() - t0)
    if prog.mode != "run":
        return Result("rust", prog.name, False, f"unknown harness mode '{prog.mode}'")
    build = subprocess.run(
        ["cargo", "build", "-q", *pkg_args, "--example", prog.name],
        cwd=prog.workspace, capture_output=True, text=True, env=cargo_env(),
    )
    if build.returncode != 0:
        return Result("rust", prog.name, False, build.stderr[-3000:], time.time() - t0)
    if build.stderr.strip():
        # Warnings: the book's examples must have none.
        return Result("rust", prog.name, False, "compiler warnings:\n" + build.stderr[-3000:])
    timeout = float(prog.opts.get("timeout", 60))
    args = shlex.split(prog.opts.get("args", ""))
    cmd = ["cargo", "run", "-q", *pkg_args, "--example", prog.name, "--", *args]
    try:
        res = subprocess.run(cmd, cwd=prog.workspace, capture_output=True, text=True,
                             env=cargo_env(), timeout=timeout)
    except subprocess.TimeoutExpired:
        return Result("rust", prog.name, False, f"timed out after {timeout:.0f}s", time.time() - t0)
    secs = time.time() - t0
    if res.returncode != 0:
        return Result("rust", prog.name, False,
                      f"exit code {res.returncode}\n{res.stdout[-1500:]}{res.stderr[-1500:]}", secs)
    return compare_output("rust", prog.snapshot or prog.name, res.stdout, bless, secs)


def compare_output(kind: str, name: str, stdout: str, bless: bool, secs: float) -> Result:
    snap = OUTPUT / f"{name}.txt"
    if bless:
        OUTPUT.mkdir(parents=True, exist_ok=True)
        snap.write_text(stdout)
        return Result(kind, name, True, "blessed", secs)
    if not snap.exists():
        return Result(kind, name, False, f"no snapshot {snap.relative_to(ROOT)} (run with --bless)", secs)
    if snap.read_text() != stdout:
        return Result(kind, name, False, diff(snap.read_text(), stdout), secs)
    return Result(kind, name, True, "", secs)


@functools.cache
def has_toolchain(name: str) -> bool:
    res = subprocess.run(["rustup", "run", name, "rustc", "--version"], capture_output=True)
    return res.returncode == 0


@functools.cache
def has_target(name: str) -> bool:
    """Is the standard library (or only `core`) of a target installed?"""
    res = subprocess.run(["rustc", "--print", "target-libdir", "--target", name],
                         cwd=RUST, capture_output=True, text=True)
    return res.returncode == 0 and any(Path(res.stdout.strip()).glob("libcore-*.rlib"))


def run_command(path: Path, bless: bool) -> Result:
    t0 = time.time()
    d = parse_directive(path)
    if d is None or d[0] != "command":
        return Result("command", path.stem, False, "needs a '# harness: command' directive")
    toolchain = d[2].get("needs")
    if toolchain and not has_toolchain(toolchain):
        return Result("command", path.stem, True, f"SKIPPED: no toolchain {toolchain}")
    res = subprocess.run(["sh", "-eu", str(path)], cwd=TUPLED, capture_output=True, text=True,
                         env=cargo_env())
    secs = time.time() - t0
    if res.returncode != 0:
        return Result("command", path.stem, False,
                      f"exit code {res.returncode}\n{res.stdout[-1500:]}{res.stderr[-1500:]}", secs)
    return compare_output("command", path.stem, res.stdout, bless, secs)


def diff(expected: str, actual: str) -> str:
    import difflib

    lines = difflib.unified_diff(expected.splitlines(), actual.splitlines(),
                                 "snapshot", "actual", lineterm="", n=2)
    return "output differs from snapshot:\n" + "\n".join(list(lines)[:40])


# --------------------------------------------------------------------------------------
# compile-fail
# --------------------------------------------------------------------------------------

TRAILER_RE = re.compile(
    r"^(error: aborting due to .*|For more information about (this|an) error.*|"
    r"Some errors have detailed explanations.*|warning: \d+ warnings? emitted)$"
)


@functools.cache
def std_source_paths() -> tuple[str, str]:
    """The local path of the standard library's source (the rust-src component),
    which depends on the machine, and the path rustc shows without it."""
    def rustc(*args: str) -> str:
        return subprocess.run(["rustc", *args], cwd=RUST, capture_output=True,
                              text=True, check=True).stdout
    sysroot = Path(rustc("--print", "sysroot").strip())
    commit = re.search(r"^commit-hash: (\S+)$", rustc("-vV"), re.M).group(1)
    return str(sysroot / "lib" / "rustlib" / "src" / "rust"), f"/rustc/{commit}"


@functools.cache
def workspace_libraries(workspace: Path, features: str | None = None,
                        target: str | None = None) -> tuple[dict[str, str], list[str]]:
    """Build the libraries of a workspace once, or, for a choice of features or
    another target, those of its root package.

    Returns the path of the artifact (the .rlib, or the dynamic library of a
    procedural macro) of every library crate name (`mini_axum`), and the
    directories that hold them all: Cargo gives each crate its own, and rustc
    needs those of the indirect dependencies too.
    """
    if features is None and target is None:
        what = ["--workspace"]
    else:
        what = ["-p", package_name(workspace)]
        if features is not None:
            what += ["--no-default-features", "--features", "" if features == "none" else features]
        if target is not None:
            what += ["--target", target]
    res = subprocess.run(
        ["cargo", "build", *what, "--lib", "--message-format=json-render-diagnostics"],
        cwd=workspace, capture_output=True, text=True, env=cargo_env(),
    )
    if res.returncode != 0:
        raise SystemExit("building the workspace libraries failed:\n" + res.stderr[-3000:])
    libs: dict[str, str] = {}
    dirs: dict[str, None] = {}  # an ordered set
    for line in res.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if msg.get("reason") != "compiler-artifact":
            continue
        target = msg["target"]
        kinds = set(target["kind"])
        if not kinds & {"lib", "rlib", "proc-macro"}:
            continue
        files = [f for f in msg["filenames"] if not f.endswith((".rmeta", ".d"))]
        if not files:
            continue
        name = target["name"].replace("-", "_")
        libs[name] = files[0]
        dirs[str(Path(files[0]).parent)] = None
    return libs, list(dirs)


REGISTRY_RE = re.compile(r"/[^\s:]*/registry/src/index\.crates\.io-[0-9a-f]+/")
LONG_TYPE_RE = re.compile(r"'[^']*?([A-Za-z0-9_]+)\.long-type-\d+\.txt'")


def normalize_stderr(text: str) -> str:
    local, portable = std_source_paths()
    text = text.replace(local, portable)
    # Paths into this repository (spans in the workspace libraries).
    text = text.replace(str(RUST) + os.sep, "")
    # Paths into the sources that Cargo downloaded from crates.io.
    text = REGISTRY_RE.sub("$CARGO_REGISTRY/", text)
    # rustc writes very long type names to a file whose name depends on the
    # output directory and on a hash; keep only the crate name.
    text = LONG_TYPE_RE.sub(lambda m: f"'{m.group(1)}.long-type.txt'", text)
    lines = [ln.rstrip() for ln in text.splitlines()]
    lines = [ln for ln in lines if not TRAILER_RE.match(ln)]
    while lines and not lines[-1].strip():
        lines.pop()
    return "\n".join(lines) + "\n"


def run_compile_fail(path: Path, bless: bool, codes_only: bool, show: bool = False) -> Result:
    t0 = time.time()
    d = parse_directive(path)
    rel = path.relative_to(RUST)
    if d is None or d[0] != "compile-fail" or not d[1]:
        return Result("compile-fail", path.stem, False,
                      "needs a '// harness: compile-fail E0xxx' or "
                      "'// harness: compile-fail \"message\"' directive")
    codes = [w for w in d[1] if ERROR_CODE_RE.fullmatch(w)]
    texts = [w for w in d[1] if not ERROR_CODE_RE.fullmatch(w)]
    edition = d[2].get("edition", default_edition())
    externs: list[str] = []
    workspace = d[2].get("workspace", "main")
    if workspace not in WORKSPACES:
        return Result("compile-fail", path.stem, False, f"unknown workspace '{workspace}'")
    target, features = d[2].get("target"), d[2].get("features")
    if target and not has_target(target):
        return Result("compile-fail", path.stem, True, f"SKIPPED: target {target} is not installed")
    if features or target:
        workspace = "tupled"
    for name in filter(None, d[2].get("extern", "").split(",")):
        libs, dirs = workspace_libraries(WORKSPACES[workspace], features, target)
        if name not in libs:
            return Result("compile-fail", path.stem, False,
                          f"extern={name}: no such library in the workspace "
                          f"({len(libs)} libraries known)")
        externs += ["--extern", f"{name}={libs[name]}"]
    if externs:
        externs += [arg for d in dirs for arg in ("-L", f"dependency={d}")]
    with tempfile.TemporaryDirectory() as tmp:
        cmd = ["rustc", "--edition", edition, "--crate-type", "lib", "--emit=metadata",
               "--color", "never", "-A", "warnings", "--crate-name", path.stem,
               # As Cargo does: without it, rustc accepts every name in a `#[cfg(..)]`.
               "--check-cfg", "cfg()",
               *(["--target", target] if target else []),
               *(["--cfg", d[2]["cfg"]] if "cfg" in d[2] else []),
               *externs, "-o", str(Path(tmp) / f"{path.stem}.rmeta"), str(rel)]
        res = subprocess.run(cmd, cwd=RUST, capture_output=True, text=True)
    secs = time.time() - t0
    if res.returncode == 0:
        return Result("compile-fail", path.stem, False, "compiled successfully, but must not", secs)
    missing = [c for c in codes if f"error[{c}]" not in res.stderr]
    missing += [repr(t) for t in texts if t not in res.stderr]
    if missing:
        return Result("compile-fail", path.stem, False,
                      f"expected {', '.join(missing)}; got:\n{res.stderr[-2500:]}", secs)
    text = normalize_stderr(res.stderr)
    if show:
        print(text)
    snap = path.with_suffix(".stderr")
    if bless:
        snap.write_text(text)
        return Result("compile-fail", path.stem, True, "blessed", secs)
    if codes_only:
        return Result("compile-fail", path.stem, True, "", secs)
    if not snap.exists():
        return Result("compile-fail", path.stem, False,
                      f"no snapshot {snap.relative_to(ROOT)} (run with --bless)", secs)
    if snap.read_text() != text:
        return Result("compile-fail", path.stem, False, diff(snap.read_text(), text), secs)
    return Result("compile-fail", path.stem, True, "", secs)


# --------------------------------------------------------------------------------------
# package tests
# --------------------------------------------------------------------------------------

def run_tests() -> list[Result]:
    results = []
    pkgs = [(package_name(ws), ws) for ws in WORKSPACES.values()]
    crates = RUST / "crates"
    if crates.is_dir():
        pkgs += [(package_name(c), RUST) for c in sorted(crates.iterdir())
                 if (c / "Cargo.toml").exists()]
    pkgs.append((package_name(TUPLED / "macros"), TUPLED))
    for pkg, workspace in pkgs:
        t0 = time.time()
        res = subprocess.run(["cargo", "test", "-q", "-p", pkg], cwd=workspace,
                             capture_output=True, text=True, env=cargo_env())
        ok = res.returncode == 0
        results.append(Result("test", pkg, ok, "" if ok else (res.stdout + res.stderr)[-3000:],
                              time.time() - t0))
    return results


# --------------------------------------------------------------------------------------
# main
# --------------------------------------------------------------------------------------

def selected(name: str, only: str | None) -> bool:
    """Does an artifact name match --only?

    A bare chapter (`ch2`, `ch02`) selects exactly that chapter, so that `ch1` does
    not also select chapters 10-19; an appendix (`appA`) works the same way;
    anything else is a plain name prefix.
    """
    if not only:
        return True
    m = re.fullmatch(r"ch(\d+)", only, re.I)
    if m:
        return name.lower().startswith(f"ch{int(m.group(1)):02d}_")
    m = re.fullmatch(r"app([A-Za-z])", only, re.I)
    if m:
        return name.lower().startswith(f"app{m.group(1).lower()}_")
    return name.startswith(only)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--only", help="only artifacts whose name starts with this prefix (e.g. ch05)")
    ap.add_argument("--rust", action="store_true", help="run the Rust examples and the commands")
    ap.add_argument("--compile-fail", action="store_true", help="check the compile-fail programs")
    ap.add_argument("--tests", action="store_true", help="also run cargo test for every package")
    ap.add_argument("--bless", action="store_true", help="rewrite output and diagnostic snapshots")
    ap.add_argument("--codes-only", action="store_true",
                    help="compile-fail: check error codes and texts but not the diagnostic snapshot")
    ap.add_argument("--show", action="store_true",
                    help="compile-fail: print the (normalized) diagnostics of each program")
    a = ap.parse_args()
    everything = not (a.rust or a.compile_fail)
    results: list[Result] = []

    if a.rust or everything:
        for prog in discover_rust():
            if not selected(prog.snapshot or prog.name, a.only):
                continue
            r = run_rust(prog, a.bless)
            results.append(r)
            report(r)
        for path in sorted(COMMANDS.glob("*.sh")):
            if not selected(path.stem, a.only):
                continue
            r = run_command(path, a.bless)
            results.append(r)
            report(r)
    if a.compile_fail or everything:
        for path in sorted(COMPILE_FAIL.glob("*.rs")):
            if not selected(path.stem, a.only):
                continue
            r = run_compile_fail(path, a.bless, a.codes_only, a.show)
            results.append(r)
            report(r)
    if a.tests:
        for r in run_tests():
            results.append(r)
            report(r)

    failed = [r for r in results if not r.ok]
    print(f"\n{len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed else 0


def report(r: Result) -> None:
    status = "ok  " if r.ok else "FAIL"
    extra = f" ({r.detail})" if r.ok and r.detail else ""
    print(f"{status} {r.kind:<13} {r.name:<36} {r.seconds:5.1f}s{extra}")
    if not r.ok and r.detail:
        print("     " + r.detail.replace("\n", "\n     "))
    sys.stdout.flush()


if __name__ == "__main__":
    sys.exit(main())
