#!/usr/bin/env python3
"""Dump every <pre><code> example block in an AoC puzzle .md as a ready-to-paste
Rust string literal, with the surrounding prose so the expected value can be read.

Usage: python3 extract_examples.py dayNN/N.md
"""
import html
import re
import sys

TAG = re.compile(r"<[^>]+>")
PRE = re.compile(r"<pre><code>(.*?)</code></pre>", re.DOTALL)
PART2 = '<h2 id="part2">'


def text(fragment: str) -> str:
    return " ".join(html.unescape(TAG.sub("", fragment)).split())


def rust_literal(s: str) -> str:
    if "\n" not in s and '"' not in s and "\\" not in s:
        return f'"{s}"'
    hashes = "#"
    while f'"{hashes}' in s:
        hashes += "#"
    return f'r{hashes}"{s}"{hashes}'


def main(path: str) -> None:
    doc = open(path, encoding="utf-8").read()
    part2_at = doc.find(PART2)
    blocks = list(PRE.finditer(doc))
    for i, m in enumerate(blocks, 1):
        body = html.unescape(TAG.sub("", m.group(1)))
        if body.endswith("\n"):
            body = body[:-1]
        prev_end = blocks[i - 2].end() if i > 1 else 0
        next_start = blocks[i].start() if i < len(blocks) else len(doc)
        part = 2 if part2_at != -1 and m.start() > part2_at else 1
        print(f"=== block {i} | part {part} | {len(body.splitlines())} line(s)")
        print(f"before: {text(doc[prev_end:m.start()])[-400:]}")
        print(f"after:  {text(doc[m.end():next_start])[:400]}")
        print(rust_literal(body))
        print()
    if part2_at != -1 and not any(m.start() > part2_at for m in blocks):
        print("note: part two is present but has no new <pre> blocks; "
              "its examples reuse part one's data (check the 'after' prose).")


if __name__ == "__main__":
    main(sys.argv[1])
