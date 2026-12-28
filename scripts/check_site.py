#!/usr/bin/env python3
"""Check that the built website has a page for every address of ours in profiles.ttl.

Usage: check_site.py <folder of the site>
"""
from __future__ import annotations

import sys
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin

from profile_data import SOURCE, Data


class Page(HTMLParser):
    """The ids, links and code of a page, and whether it sends the reader on."""

    def __init__(self, html: str, address: str):
        super().__init__()
        self.ids: list[str] = []
        self.links: set[str] = set()
        self.code: list[str] = []
        self.address = address
        self._in_code = False
        self.redirect = False
        self.feed(html)

    def handle_starttag(self, tag, attrs):
        values = dict(attrs)
        if values.get('id'):
            self.ids.append(values['id'])
        if tag == 'a' and values.get('href'):
            self.links.add(urljoin(self.address, values['href']))
        if tag == 'code':
            self.code.append('')
            self._in_code = True
        if tag == 'meta' and (values.get('http-equiv') or '').lower() == 'refresh':
            self.redirect = True

    def handle_endtag(self, tag):
        if tag == 'code':
            self._in_code = False

    def handle_data(self, data):
        if self._in_code:
            self.code[-1] += data


def problems(site: Path, data: Data) -> list[str]:
    """What is missing, one line for each thing."""
    found = []
    addresses = [p.iri for p in data.profiles if data.is_ours(p.iri)]
    addresses += [data.conf + local for local in data.own_terms()]
    # The profiles with an address of the W3C have a page here too.
    addresses += [data.base + p.token for p in data.profiles if not data.is_ours(p.iri)]
    pages: dict[str, Page | None] = {}
    for address in addresses:
        route, _, anchor = address.removeprefix(data.base).partition('#')
        if route not in pages:
            path = site / route / 'index.html'
            # GitHub Pages sends the address without a slash on to the one with a slash.
            pages[route] = (Page(path.read_text(encoding='utf-8'), f'{data.base}{route}/')
                            if path.is_file() else None)
            page = pages[route]
            if page and page.redirect:
                found.append(f'{address}: the page only sends the reader on')
            if page and data.data_file not in page.links:
                found.append(f'{address}: the page has no link to {data.data_file}')
        page = pages[route]
        if page is None:
            found.append(f'{address}: no page')
        elif anchor and page.ids.count(anchor) != 1:
            found.append(f'{address}: {page.ids.count(anchor)} places with this name')
        elif not anchor and route not in page.code:
            found.append(f'{address}: the page does not have the token')
    copy = site / data.data_file.removeprefix(data.base)
    if not copy.is_file():
        found.append(f'{data.data_file}: no file')
    elif copy.read_bytes() != SOURCE.read_bytes():
        found.append(f'{data.data_file}: not the same as profiles.ttl')
    if not (site / 'index.html').is_file():
        found.append(f'{data.base}: no page')
    return found


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    data = Data.load()
    found = problems(Path(sys.argv[1]), data)
    for problem in found:
        print(problem, file=sys.stderr)
    if not found:
        print(f'{len(data.profiles)} profiles and {len(data.own_terms())} terms have a page')
    return 1 if found else 0


if __name__ == '__main__':
    sys.exit(main())
