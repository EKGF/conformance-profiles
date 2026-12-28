#!/usr/bin/env python3
"""Add the new stable tokens to released-tokens.txt. Run it before a release."""
import sys

from profile_data import ROOT, Data

FILE = ROOT / 'released-tokens.txt'


def stable(data: Data) -> dict[str, str]:
    """The tokens and addresses that a release has."""
    return {p.token: p.iri for p in data.profiles if not p.is_draft}


def merged(released: str, profiles: dict[str, str]) -> str:
    """The new text of the file. It only adds lines, and refuses a list that lost one."""
    lines = released.splitlines()
    comments = [line for line in lines if line.startswith('#')]
    entries = dict(line.split(' ', 1) for line in lines if line and not line.startswith('#'))
    for token, iri in entries.items():
        if profiles.get(token) != iri:
            raise ValueError(f'{token} {iri} was released, and is gone or a draft')
    return '\n'.join(comments + [f'{t} {i}' for t, i in sorted(profiles.items())]) + '\n'


def main() -> int:
    try:
        text = merged(FILE.read_text(encoding='utf-8'), stable(Data.load()))
    except ValueError as error:
        print(error, file=sys.stderr)
        return 1
    FILE.write_text(text, encoding='utf-8', newline='\n')
    return 0


if __name__ == '__main__':
    sys.exit(main())
