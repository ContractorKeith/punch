"""Ban code comments, with a per-file ratchet baseline. See docs/adr/0000-no-code-comments.md."""

import argparse
import io
import subprocess
import sys
import tokenize
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / "scripts" / "comment-baseline.txt"
PATTERNS = ["*.rs", "*.py", "*.sh", "*.sql"]
SHEBANG_SHELL = ("#!/bin/sh", "#!/bin/bash", "#!/usr/bin/env bash", "#!/usr/bin/env sh")
ALLOWED_PREFIXES = ("// SAFETY:",)


def tracked_files():
    out = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT).decode()
    for name in filter(None, out.split("\0")):
        path = ROOT / name
        if not path.is_file():
            continue
        if any(path.match(p) for p in PATTERNS):
            yield name
        elif not path.suffix:
            try:
                first = path.open("rb").readline().decode("utf-8", "replace").strip()
            except OSError:
                continue
            if first in SHEBANG_SHELL:
                yield name


def rust_comments(text):
    found, i, n, line = [], 0, len(text), 1
    while i < n:
        c = text[i]
        if c == "\n":
            line += 1
            i += 1
        elif text.startswith("//", i):
            end = text.find("\n", i)
            end = n if end == -1 else end
            found.append((line, text[i:end].strip()))
            i = end
        elif text.startswith("/*", i):
            start, depth, i = line, 1, i + 2
            while i < n and depth:
                if text.startswith("/*", i):
                    depth, i = depth + 1, i + 2
                elif text.startswith("*/", i):
                    depth, i = depth - 1, i + 2
                else:
                    line += text[i] == "\n"
                    i += 1
            found.append((start, "/* */"))
        elif c == "r" and i + 1 < n and text[i + 1] in '#"' and not (text[i - 1 : i].isalnum() or text[i - 1 : i] == "_"):
            j = i + 1
            while j < n and text[j] == "#":
                j += 1
            if j < n and text[j] == '"':
                close = '"' + "#" * (j - i - 1)
                end = text.find(close, j + 1)
                end = n if end == -1 else end + len(close)
                line += text.count("\n", i, end)
                i = end
            else:
                i += 1
        elif c == '"':
            i += 1
            while i < n and text[i] != '"':
                if text[i] == "\\":
                    i += 1
                line += text[i] == "\n" if i < n else 0
                i += 1
            i += 1
        elif c == "'":
            if text.startswith("\\", i + 1):
                end = text.find("'", i + 2)
                i = end + 1 if end != -1 else n
            elif i + 2 < n and text[i + 2] == "'":
                i += 3
            else:
                i += 1
        else:
            i += 1
    return found


def python_comments(text):
    tokens = tokenize.generate_tokens(io.StringIO(text).readline)
    return [(t.start[0], t.string) for t in tokens if t.type == tokenize.COMMENT and not (t.start[0] == 1 and t.string.startswith("#!"))]


def line_comments(text, marker):
    found = []
    for number, raw in enumerate(text.splitlines(), 1):
        s = raw.strip()
        if s.startswith(marker) and not (number == 1 and s.startswith("#!")):
            found.append((number, s))
    return found


def comments(name):
    text = (ROOT / name).read_text(encoding="utf-8")
    if name.endswith(".rs"):
        found = rust_comments(text)
    elif name.endswith(".py"):
        found = python_comments(text)
    elif name.endswith(".sql"):
        found = line_comments(text, "--")
    else:
        found = line_comments(text, "#")
    kept, allowed_line = [], None
    for number, body in found:
        continues = allowed_line == number - 1 and body.startswith("//") and not body.startswith("///")
        if body.startswith(ALLOWED_PREFIXES) or continues:
            allowed_line = number
        else:
            kept.append((number, body))
    return kept


def read_baseline():
    if not BASELINE.exists():
        return {}
    entries = {}
    for raw in BASELINE.read_text().splitlines():
        if raw.strip():
            count, name = raw.split(maxsplit=1)
            entries[name] = int(count)
    return entries


def write_baseline(counts):
    lines = [f"{count} {name}" for name, count in sorted(counts.items()) if count]
    BASELINE.write_text("\n".join(lines) + ("\n" if lines else ""))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="print every comment with its location")
    parser.add_argument("--update", action="store_true", help="lower the baseline to current counts; never raises it")
    args = parser.parse_args()

    found = {name: comments(name) for name in tracked_files()}
    if args.list:
        for name, items in sorted(found.items()):
            for number, text in items:
                print(f"{name}:{number}: {text}")
    counts = {name: len(items) for name, items in found.items() if items}
    baseline = read_baseline()

    if args.update:
        raised = {n: c for n, c in counts.items() if c > baseline.get(n, 0)}
        if raised:
            for name, count in sorted(raised.items()):
                print(f"{name}: {count} comments, baseline {baseline.get(name, 0)}; delete them instead", file=sys.stderr)
            return 1
        write_baseline(counts)
        return 0

    errors = []
    for name in sorted(set(counts) | set(baseline)):
        now, allowed = counts.get(name, 0), baseline.get(name, 0)
        if now > allowed:
            errors.append(f"{name}: {now} comments, baseline allows {allowed}. Delete them or record the decision in docs/adr.")
        elif now < allowed:
            errors.append(f"{name}: {now} comments, baseline still allows {allowed}. Run `python3 scripts/comment_lint.py --update` to ratchet down.")
    for error in errors:
        print(error, file=sys.stderr)
    if not errors:
        print(f"comment lint ok: {sum(counts.values())} comments remain in {len(counts)} baselined files")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
