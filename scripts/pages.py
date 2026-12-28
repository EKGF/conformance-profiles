"""Write the Markdown pages in docs/ that GraphArch turns into the website."""
from __future__ import annotations

import re
from pathlib import Path

from profile_data import ROOT, Data, DataError, Profile

TEXTS = ROOT / 'docs' / 'texts'
MADE = '<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->\n'


def plain(value: str) -> str:
    """A text in which nothing is markup."""
    return re.sub(r'([\\`*_\[\]<>|])', r'\\\1', value)


def link(name: str, address: str) -> str:
    return f'[{plain(name)}]({address})'


def quoted(value: str) -> str:
    return '"' + value.replace('\\', '\\\\').replace('"', '\\"') + '"'


class Pages:
    def __init__(self, data: Data, texts: dict[str, str]):
        self.data = data
        self.texts = texts
        self.profiles = data.by_iri()
        tokens = {p.token for p in data.profiles}
        for token, content in texts.items():
            if token not in tokens:
                raise DataError(f'docs/texts/{token}.md: there is no profile {token}')
            if not content.strip() or re.search(r'(?m)\A---|^# ', content):
                raise DataError(f'docs/texts/{token}.md: a text has no front matter and no '
                                'heading of the first level, and it is not empty')

    @staticmethod
    def read_texts(folder: Path = TEXTS) -> dict[str, str]:
        """The optional texts, by token."""
        return {path.stem: path.read_text(encoding='utf-8')
                for path in sorted(folder.glob('*.md')) if path.name != 'README.md'}

    def files(self) -> dict[str, str]:
        """The path of each page beneath docs/ and its text."""
        files = {f'profiles/{p.token}.md': self.profile(p) for p in self.data.profiles}
        files['profiles/README.md'] = self.overview()
        files['terms.md'] = self.terms()
        return files

    @staticmethod
    def front(title: str, route: str, description: str, subject: str = '') -> str:
        lines = ['---', f'title: {quoted(title)}', f'permalink: /{route}/']
        # A page about a subject takes the description from the data; a second one is a conflict.
        lines += (['grapharch:', f'  subject: {quoted(subject)}'] if subject
                  else [f'description: {quoted(description)}'])
        return '\n'.join(lines + ['---', '', MADE, f'# {plain(title)}', ''])

    def term(self, iri: str, folder: str = '../') -> str:
        local = iri.removeprefix(self.data.conf)
        return link(self.data.term_label(local), f'{folder}terms.md#{local}')

    def related(self, iris: list[str]) -> str:
        return ', '.join(link(self.profiles[iri].label, f'{self.profiles[iri].token}.md')
                         for iri in iris)

    def profile(self, p: Profile) -> str:
        rows = [('Token', f'`{p.token}`'),
                ('Address', f'`{p.iri}`' + ('' if self.data.is_ours(p.iri) else
                                            ' (of the publisher of the specification)')),
                ('Group', self.term(p.group)), ('Status', self.term(p.status)),
                ('Token is', self.term(p.stability))]
        if p.product:
            rows += [('Product', self.term(p.product)), ('Product version', p.product_version)]
            rows += [('Variant', f'`{p.variant}`')] if p.variant else []
        if p.document:
            document = self.data.documents[p.document]
            details = [part for part in (
                f'version {document.version}' if document.version else '', document.date) if part]
            rows += [('Specification', link(document.title, p.specification)
                      + (f' ({", ".join(details)})' if details else '')),
                     ('Publisher', self.term(document.publisher)),
                     ('Access', self.term(document.access))]
        everyone = self.data.profiles
        rows += [(name, self.related(iris)) for name, iris in (
            ('Is a profile of', p.is_profile_of),
            ('Has the profiles', [q.iri for q in everyone if p.iri in q.is_profile_of]),
            ('Requires', p.requires),
            ('Is required by', [q.iri for q in everyone if p.iri in q.requires]),
            ('Has the parts', p.parts),
            ('Is a part of', [q.iri for q in everyone if p.iri in q.parts]),
            ('Replaces', p.replaces),
            ('Is replaced by', [q.iri for q in everyone if p.iri in q.replaces]),
            ('Is close to', p.close_to),
            ('Also close to it', [q.iri for q in everyone if p.iri in q.close_to]),
        ) if iris]
        for options in p.options:
            rows.append(('Options of a claim', self.term(options)))
        if p.formats:
            rows.append(('Format', ', '.join(f'<{iri}>' for iri in p.formats)))
        for test in p.tests:
            note = f': {plain(test.note)}' if test.note else ''
            rows.append(('Tests', f'<{test.address}>{note}'))
        parts = [self.front(p.label, p.token, p.description, p.iri), plain(p.description), '']
        if p.token in self.texts:
            parts += [self.texts[p.token].strip(), '']
        parts += ['## Facts', '', '| Fact | Value |', '| --- | --- |',
                  *(f'| **{name}** | {value} |' for name, value in rows), '',
                  self.data_link()]
        return '\n'.join(parts) + '\n'

    def data_link(self) -> str:
        return f'The same facts for programs: [profiles.ttl]({self.data.data_file}) (Turtle).'

    def overview(self) -> str:
        parts = [self.front('All profiles', 'profiles', self.data.description),
                 plain(self.data.description), '',
                 'A program uses the token. The table says whose specification it is, how far '
                 'that has come, and whether the address of the profile is ours. The token of a draft '
                 'can still change.', '']
        for group in self.data.groups.values():
            parts += [f'## {plain(group.label)}', '', plain(group.definition), '',
                      '| Profile | Token | Token is | Publisher | Status | Address |',
                      '| --- | --- | --- | --- | --- | --- |']
            for p in self.data.profiles:
                if p.group != group.iri:
                    continue
                publisher = (self.term(self.data.documents[p.document].publisher)
                             if p.document else '')
                owner = 'ours' if self.data.is_ours(p.iri) else f'`{p.iri}`'
                parts.append(f'| {link(p.label, p.token + ".md")} | `{p.token}` '
                             f'| {self.term(p.stability)} | {publisher} '
                             f'| {self.term(p.status)} | {owner} |')
            parts.append('')
        return '\n'.join(parts + [self.data_link()]) + '\n'

    def terms(self) -> str:
        parts = [self.front('Terms', 'terms', 'The words of our own that describe the profiles.'),
                 'These are the words of our own in the data. The other words come from the '
                 '[Profiles Vocabulary](https://www.w3.org/TR/dx-prof/), Dublin Core, SKOS and '
                 'RDF Schema.', '']
        for local in self.data.own_terms():
            types = {t.rsplit('#', 1)[-1].rsplit('/', 1)[-1] for t in self.data.term_types(local)}
            parts += [f'<a id="{local}"></a>', '', f'## conf:{local}', '',
                      f'**{plain(self.data.term_label(local))}** ({", ".join(sorted(types))}). '
                      f'{plain(self.data.term_definition(local))}', '',
                      f'`{self.data.conf}{local}`', '']
        return '\n'.join(parts + [self.data_link()]) + '\n'
