#!/usr/bin/env python3
"""Make the Rust code and the pages from profiles.ttl, and the links to profiles in the guide.

`--check` changes nothing and fails when a file is not up to date.
"""
from __future__ import annotations

import argparse
import re
import subprocess
import sys

from links import Links
from pages import Pages
from profile_data import ROOT, Data, DataError
from rust_source import RustSource
from turtle_subset import TurtleError

SITE = ROOT / '.grapharch' / 'grapharch.ttl'
# Folders in which every file with this ending is made by this script.
OWNED = [('src/generated', '*.rs'), ('docs/profiles', '**/*.md')]
# Pages and texts by hand in which this script makes each token a link.
GUIDE = ['docs/*.md', 'docs/families/*.md', 'docs/guide/*.md', 'docs/texts/*.md']
# Files by hand that can have an address of ours in them.
BY_HAND = ['*.md', *GUIDE, 'src/*.rs', 'tests/*.rs']
ADDRESS = re.compile(r'https?://(?!github\.com)[^\s<>"\'`)]*/conformance-profiles/')


def rustfmt(name: str, text: str) -> str:
    done = subprocess.run(['rustfmt', '--edition', '2024', '--config-path', str(ROOT)],
                          input=text, capture_output=True, encoding='utf-8', cwd=ROOT)
    if done.returncode or done.stderr:
        raise DataError(f'rustfmt refuses {name}: {done.stderr}')
    return done.stdout


def wanted(data: Data) -> dict[str, str]:
    """The path of every made file and its text."""
    files = {f'src/generated/{name}': rustfmt(name, text)
             for name, text in RustSource(data).files().items()}
    links = Links(data)
    guide = {name: links.filled_in(name, (ROOT / 'docs' / name).read_text(encoding='utf-8'))
             for name in guide_pages()}
    texts = {name.removeprefix('texts/').removesuffix('.md'): text for name, text in guide.items()
             if name.startswith('texts/') and name != 'texts/README.md'}
    files |= {f'docs/{name}': text
              for name, text in (guide | Pages(data, texts).files()).items()}
    site, count = re.subn(r'(ga:publicationUrl )<[^>]*>', rf'\g<1><{data.base}>',
                          SITE.read_text(encoding='utf-8'))
    if count != 1:
        raise DataError(f'{SITE} needs one ga:publicationUrl')
    return files | {'.grapharch/grapharch.ttl': site}


def guide_pages() -> list[str]:
    """The pages and texts by hand, beneath docs/."""
    docs = ROOT / 'docs'
    return sorted({path.relative_to(docs).as_posix() for pattern in GUIDE
                   for path in ROOT.glob(pattern)} - {'terms.md'})


def old_addresses(data: Data) -> list[str]:
    """Files by hand with an address that is no longer the base."""
    return [str(path.relative_to(ROOT)) for pattern in BY_HAND for path in ROOT.glob(pattern)
            if any(found != data.base
                   for found in ADDRESS.findall(path.read_text(encoding='utf-8')))]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='only say what is not up to date')
    check = parser.parse_args().check
    try:
        data = Data.load()
        files = wanted(data)
    except (DataError, TurtleError) as error:
        print(error, file=sys.stderr)
        return 1
    present = {path.relative_to(ROOT).as_posix() for folder, pattern in OWNED
               for path in (ROOT / folder).glob(pattern)}
    problems = [f'{name}: not made by the generator' for name in sorted(present - set(files))]
    for name, text in files.items():
        path = ROOT / name
        if path.is_file() and path.read_text(encoding='utf-8') == text:
            continue
        problems.append(f'{name}: not up to date')
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding='utf-8', newline='\n')
    if not check:
        for name in present - set(files):
            (ROOT / name).unlink()
        print(f'{len(problems)} files changed')
        problems = []
    problems += [f'{name}: has an address that is not {data.base}' for name in old_addresses(data)]
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems and check:
        print('Run: python3 scripts/generate.py', file=sys.stderr)
    return 1 if problems else 0


if __name__ == '__main__':
    sys.exit(main())
