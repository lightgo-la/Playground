"""Writes THIRD-PARTY-NOTICES.txt for everything linked into the Windows build."""

import json
import re
import subprocess
import textwrap
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXTRA = ROOT / "tools" / "licenses"
TARGET = "x86_64-pc-windows-msvc"
WIDTH = 92

# Every crate is used under the first of these that it offers.
PREFERENCE = ["MIT", "ISC", "Zlib", "BSD-3-Clause", "Apache-2.0", "Unicode-3.0"]
FILE_HINTS = {"MIT": "mit", "Zlib": "zlib", "BSD-3-Clause": "bsd", "Apache-2.0": "apache", "Unicode-3.0": "unicode"}
BODY_START = {
    "MIT": "Permission is hereby granted",
    "ISC": "Permission to use, copy",
    "Zlib": "This software is provided",
    "BSD-3-Clause": "Redistribution and use",
}
# Published without a license file; the text comes from the project's repository.
MISSING_FILES = {
    "emilk/egui": "egui",
    "embassy-rs/embassy": "embassy",
    "AccessKit/accesskit": "accesskit",
    "aclysma/profiling": "profiling",
    "tosc-rs/scoped-mutex": "scoped-mutex",
    "reem/rust-void": "void",
}
# Linked in through the Rust standard library.
RUST_STD = {
    "Rust standard library": [
        "Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)",
        "Copyright (c) 2014 Alex Crichton (backtrace)",
        "Copyright (c) 2019 The Crossbeam Project Developers (std::sync::mpmc)",
        "Copyright (c) 1991-2024 Unicode, Inc (core::unicode, Unicode License V3 below)",
    ],
    "cfg-if (std)": ["Copyright (c) 2014 Alex Crichton"],
    "hashbrown (std)": ["Copyright (c) 2016 Amanieu d'Antras"],
    "rustc-demangle (std)": ["Copyright (c) 2014 Alex Crichton"],
    "windows-link (std)": ["Copyright (c) Microsoft Corporation."],
}
FONTS = {"Inter 3.19": "Inter-OFL.txt", "JetBrains Mono 2.304": "JetBrainsMono-OFL.txt"}

INTRO = """\
Embassy Espresso Boiler PID Simulator
Third-party notices for the Windows build

The program itself is licensed under the Apache License, Version 2.0.
It contains the fonts and libraries listed here, each under its own license.
RP2040, Raspberry Pi, Embassy, Inter and JetBrains Mono are names of their respective owners,
who are not affiliated with this program and do not endorse it.
"""


def cargo(*args):
    result = subprocess.run(["cargo", *args], cwd=ROOT, check=True, capture_output=True, encoding="utf-8")
    return result.stdout


def linked_packages():
    packages = {
        f"{p['name']} v{p['version']}": p
        for p in json.loads(cargo("metadata", "--format-version", "1", "--locked"))["packages"]
    }
    tree = cargo("tree", "--locked", "-e", "normal", "--target", TARGET, "--prefix", "none", "-f", "{p}")
    names = {" ".join(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    return [packages[name] for name in sorted(names) if packages[name]["source"]]


def chosen_licenses(expression):
    for part in expression.replace("/", " OR ").split(" AND "):
        options = [option.strip(" ()") for option in part.split(" OR ")]
        yield next(license for license in PREFERENCE if license in options)


def license_texts(package, license):
    folder = Path(package["manifest_path"]).parent
    files = [f for f in sorted(folder.iterdir()) if re.match(r"(?i)(licen[sc]e|copying)", f.name)]
    hint = FILE_HINTS.get(license)
    named = [f for f in files if hint and hint in f.name.lower()]
    generic = [f for f in files if f.name.lower() in ("license", "license.md", "license.txt", "copying")]
    if named or generic:
        return [f.read_text(encoding="utf-8") for f in named or generic]
    if license == "Apache-2.0":
        return [(EXTRA / "Apache-2.0.txt").read_text(encoding="utf-8")]
    project = next(name for key, name in MISSING_FILES.items() if key in package["repository"])
    return [(EXTRA / f"{project}.txt").read_text(encoding="utf-8")]


def split_text(license, text):
    """Separates the copyright lines from the shared license wording."""
    start = BODY_START.get(license)
    if start is None:
        return [], text.strip("\n")
    if start not in text:
        raise SystemExit(f"unexpected {license} text:\n{text[:400]}")
    head, body = text.split(start, 1)
    lines = [line.strip(" /*#") for line in head.splitlines()]
    title = re.compile(r"(?i)^(the )?(mit|isc|zlib|bsd)\b.*licen[sc]e.*$|^[=-]*$")
    return [line for line in lines if not title.match(line)], (start + body).strip()


def wrap(text):
    for line in text.expandtabs(4).splitlines():
        line = line.rstrip()
        indent = line[: len(line) - len(line.lstrip())]
        yield from textwrap.wrap(line, WIDTH, subsequent_indent=indent) or [""]


def heading(title):
    return ["", "=" * WIDTH, title, "=" * WIDTH, ""]


def main():
    groups = defaultdict(dict)
    wording = {}

    def add(license, owner, text):
        copyright, body = split_text(license, text)
        key = (PREFERENCE.index(license), re.sub(r"\W+", " ", body).lower())
        wording.setdefault(key, (license, body))
        lines = groups[key].setdefault(owner, [])
        lines += [line for line in copyright if line not in lines]
        return key

    for package in linked_packages():
        for license in dict.fromkeys(chosen_licenses(package["license"])):
            for text in license_texts(package, license):
                add(license, f"{package['name']} {package['version']}", text)
    mit = max((key for key in groups if key[0] == 0), key=lambda key: len(groups[key]))
    groups[mit].update(RUST_STD)

    out = INTRO.splitlines()
    for name, file in FONTS.items():
        out += heading(f"Font: {name}")
        out += wrap((ROOT / "assets" / "fonts" / file).read_text(encoding="utf-8"))
    for key in sorted(groups, key=lambda key: (key[0], -len(groups[key]))):
        license, body = wording[key]
        out += heading(f"{license} ({len(groups[key])})")
        for owner, copyright in groups[key].items():
            out.append(owner)
            for line in copyright:
                out += textwrap.wrap(line, WIDTH, initial_indent="    ", subsequent_indent="    ")
        out += ["", *wrap(body)]
    out += heading("AccessKit: code derived from Chromium")
    out += wrap((EXTRA / "accesskit-chromium.txt").read_text(encoding="utf-8"))
    (ROOT / "THIRD-PARTY-NOTICES.txt").write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
