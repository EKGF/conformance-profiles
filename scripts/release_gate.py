#!/usr/bin/env python3
"""Say whether this commit may be released.

Only `publish = ["crates-io"]` in Cargo.toml opens the gate. A missing key keeps it closed. With an open gate, every
token has to be in released-tokens.txt: otherwise a release would have a token that nothing protects.
"""
import os
import sys
import tomllib

from profile_data import ROOT, Data
from release_tokens import FILE, merged


def is_open(manifest: str) -> bool:
    return tomllib.loads(manifest)['package'].get('publish') == ['crates-io']


def main() -> int:
    is_released = is_open((ROOT / 'Cargo.toml').read_text(encoding='utf-8'))
    if is_released:
        text = FILE.read_text(encoding='utf-8')
        if merged(text, {p.token: p.iri for p in Data.load().profiles}) != text:
            print('Run python3 scripts/release_tokens.py first', file=sys.stderr)
            return 1
    print(f'The release gate is {"open" if is_released else "closed"}')
    if output := os.environ.get('GITHUB_OUTPUT'):
        with open(output, 'a', encoding='utf-8') as stream:
            stream.write(f'open={str(is_released).lower()}\n')
    return 0


if __name__ == '__main__':
    sys.exit(main())
