"""Links to the pages of the profiles, in the pages and texts that people write."""
from __future__ import annotations

import posixpath
import re

from profile_data import Data

# `token` or [`token`](address)
TOKEN = re.compile(r'\[`(?P<linked>[a-z0-9.-]+)`\]\((?P<address>[^)\s]+)\)'
                   r'|(?<!\[)`(?P<bare>[a-z0-9.-]+)`(?!\])')
RELATIVE = re.compile(r'\]\((?![a-z]+:|/|#)([^)\s]+)\)')


class Links:
    """Knows the page of each profile. Paths are beneath docs/."""

    def __init__(self, data: Data):
        self.pages = {p.token: f'profiles/{data.family_of(p).token}/{p.token}.md'
                      for p in data.profiles}

    def to(self, token: str, folder: str) -> str:
        """The link to a profile from a page in the folder."""
        return posixpath.relpath(self.pages[token], folder or '.')

    def filled_in(self, page: str, text: str) -> str:
        """The text of a page in which each token leads to the page of its profile.

        Code blocks, headings and front matter stay as they are, and a text has no link to itself.
        """
        folder, own = posixpath.dirname(page), posixpath.basename(page).removesuffix('.md')
        own = own if folder == 'texts' else ''

        def link(match: re.Match) -> str:
            token = match['linked'] or match['bare']
            if token not in self.pages or token == own or '://' in (match['address'] or ''):
                return match[0]
            return f'[`{token}`]({self.to(token, folder)})'

        lines, fence, front = [], False, False
        for number, line in enumerate(text.split('\n')):
            if line == '---' and (number == 0 or front):
                front = not front
            if line.lstrip().startswith('```'):
                fence = not fence
            if not (fence or front or line.startswith('#')):
                line = TOKEN.sub(link, line)
            lines.append(line)
        return '\n'.join(lines)

    @staticmethod
    def moved(text: str, old: str, new: str) -> str:
        """The text of a page that goes to another folder, with links that still work."""
        def link(match: re.Match) -> str:
            path, mark, anchor = match[1].partition('#')
            return f']({posixpath.relpath(posixpath.join(old, path), new)}{mark}{anchor})'
        return RELATIVE.sub(link, text)
