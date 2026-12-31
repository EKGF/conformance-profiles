"""Write the Markdown pages in docs/ that GraphArch turns into the website."""
from __future__ import annotations

import re

from links import Links
from profile_data import REGISTRY, Data, DataError, Profile, Term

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
        self.links = Links(data)
        tokens = {p.token for p in data.profiles}
        for token, content in texts.items():
            if token not in tokens:
                raise DataError(f'docs/texts/{token}.md: there is no profile {token}')
            if not content.strip() or re.search(r'(?m)\A---|^# ', content):
                raise DataError(f'docs/texts/{token}.md: a text has no front matter and no '
                                'heading of the first level, and it is not empty')

    def files(self) -> dict[str, str]:
        """The path of each page beneath docs/ and its text."""
        files = {self.links.pages[p.token]: self.profile(p) for p in self.data.profiles}
        for place, family in enumerate(self.data.families.values(), 1):
            files[f'profiles/{family.token}/README.md'] = self.family(family, place)
        files['profiles/README.md'] = self.overview()
        files['profiles/terms.md'] = self.terms()
        return files

    @staticmethod
    def front(title: str, route: str, place: int | None, description: str,
              subject: str = '') -> str:
        """The start of a page. A page without a place is not in the menu or the search."""
        order = 'nav_exclude: true\nnoindex: true' if place is None else f'nav_order: {place}'
        lines = ['---', f'title: {quoted(title)}', order, f'permalink: /{route}/']
        # A page about a subject takes the description from the data; a second one is a conflict.
        lines += (['grapharch:', f'  subject: {quoted(subject)}'] if subject
                  else [f'description: {quoted(description)}'])
        return '\n'.join(lines + ['---', '', MADE, f'# {plain(title)}', ''])

    def term(self, iri: str, folder: str = '../') -> str:
        local = iri.removeprefix(self.data.conf)
        return link(self.data.term_label(local), f'{folder}terms.md#{local}')

    def related(self, iris: list[str]) -> str:
        return ', '.join(self.page(self.profiles[iri], 'profiles/any') for iri in iris)

    def page(self, p: Profile, folder: str) -> str:
        """The link to the page of a profile from a page in the folder."""
        return link(p.label, self.links.to(p.token, folder))

    def profile(self, p: Profile) -> str:
        family = self.data.family_of(p)
        place = self.data.of_family(family).index(p) + 1
        rows = [('Token', f'`{p.token}`'),
                ('Address', f'`{p.iri}`' + ('' if self.data.is_ours(p.iri) else
                                            ' (of the publisher of the specification)')),
                ('Family', link(family.label, f'../../families/{family.token}.md')),
                ('Group', self.term(p.group)),
                *([('Registered family', link(self.data.registered[p.registered], REGISTRY))]
                  if p.registered else []),
                ('Status', self.term(p.status)),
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
        parts = [self.front(p.label, p.token, place, p.description, p.iri)]
        if p.token in self.texts:
            rows.insert(0, ('In short', plain(p.description)))
            parts += [Links.moved(self.texts[p.token].strip(), 'texts', f'profiles/{family.token}'),
                      '']
        else:
            parts += [plain(p.description), '']
        parts += ['## Facts', '', '| Fact | Value |', '| --- | --- |',
                  *(f'| **{name}** | {value} |' for name, value in rows), '',
                  self.data_link()]
        return '\n'.join(parts) + '\n'

    def data_link(self) -> str:
        return f'The same facts for programs: [profiles.ttl]({self.data.data_file}) (Turtle).'

    def overview(self) -> str:
        parts = [self.front('All profiles', 'profiles', 5, self.data.description),
                 plain(self.data.description), '',
                 'A program uses the token. The tables say whose specification it is, how far that '
                 'has come, and whether the token can still change (draft) or not (stable). The page '
                 'of a profile has its address and all other facts.', '']
        for family in self.data.families.values():
            parts += [f'## {plain(family.label)}', '',
                      f'{plain(family.definition)} More on the page '
                      f'[{plain(family.label)}](../families/{family.token}.md).', '',
                      *self.tables(family, '###', 'profiles')]
        return '\n'.join(parts + [self.data_link()]) + '\n'

    def family(self, family: Term, place: int) -> str:
        """The page that the menu has above the profiles of a family."""
        title = f'{family.label}: profiles'
        parts = [self.front(title, f'profiles/{family.token}', place,
                            f'The profiles of the family "{family.label}".'),
                 f'{plain(family.definition)} More on the page '
                 f'[{plain(family.label)}](../../families/{family.token}.md).', '',
                 *self.tables(family, '##', f'profiles/{family.token}')]
        return '\n'.join(parts + [self.data_link()]) + '\n'

    def tables(self, family: Term, heading: str, folder: str) -> list[str]:
        """One table for each group of the family."""
        parts, up = [], '../' * folder.count('/')
        for group in self.data.groups.values():
            if group.kind != family.iri:
                continue
            parts += [f'{heading} {plain(group.label)}', ''] if group.label != family.label else []
            parts += [plain(group.definition), '',
                      '| Profile and token | Status | Token is | Publisher |',
                      '| --- | --- | --- | --- |']
            for p in self.data.profiles:
                if p.group != group.iri:
                    continue
                publisher = (self.term(self.data.documents[p.document].publisher, up)
                             if p.document else '')
                parts.append(f'| {self.page(p, folder)} `{p.token}` | {self.term(p.status, up)} '
                             f'| {self.term(p.stability, up)} | {publisher} |')
            parts.append('')
        return parts

    def terms(self) -> str:
        # Readers don't need this page in the menu. But the addresses of our terms lead here, and so do
        # the links in the facts of each profile.
        parts = [self.front('Terms', 'terms', None,
                            'The words of our own that describe the profiles.'),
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
