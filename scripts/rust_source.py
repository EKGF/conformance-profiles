"""Write the Rust files in src/generated from the data."""
from __future__ import annotations

import re

from profile_data import Data, Profile, Term

HEAD = '// Made from profiles.ttl by scripts/generate.py. Do not change this file.\n\n'
KEYWORDS = {'Self'}
DRAFT = '#[cfg(feature = "drafts")]'


def text(value: str) -> str:
    return '"' + value.replace('\\', '\\\\').replace('"', '\\"') + '"'


def option(value: str, kind: str = '{}') -> str:
    return f'Some({kind.format(value)})' if value else 'None'


def constant(token: str) -> str:
    return re.sub('[.-]', '_', token).upper()


def variant(token: str) -> str:
    name = ''.join(part.capitalize() for part in token.split('-'))
    if not re.fullmatch('[A-Z][A-Za-z0-9]*', name) or name in KEYWORDS:
        raise ValueError(f'{token!r} gives no name for Rust')
    return name


def doc(value: str) -> str:
    """A text as documentation: nothing in it is a link or markup."""
    return re.sub(r'([\[\]<>`*_\\])', r'\\\1', value)


class RustSource:
    def __init__(self, data: Data):
        self.data = data
        self.lists = {
            'Group': (data.groups, 'The part of the list that a profile belongs to.'),
            'Status': (data.statuses, 'How far the specification of a profile has come.'),
            'Stability': (data.stabilities, 'Whether the token of a profile can still change.'),
            'OptionSet': (data.option_sets, 'A set of options that a claim for a profile can name.'),
            'Access': (data.accesses, 'Whether anyone can read a specification without paying.'),
            'PublisherKind': (data.publisher_kinds, 'What sort of organization or group a publisher is.'),
            'Publisher': (data.publishers, 'Who publishes a specification.'),
            'Product': (data.products, 'The product of a compatibility profile.'),
        }
        # The drafts come last, so that the numbers are the same with and without them.
        released = [p for p in data.profiles if not p.is_draft]
        drafts = [p for p in data.profiles if p.is_draft]
        self.index = {p.iri: i for i, p in enumerate(released + drafts)}

    def files(self) -> dict[str, str]:
        """The name of each file in src/generated and its text."""
        groups = {g.token: [p for p in self.data.profiles if p.group == g.iri]
                  for g in self.data.groups.values()}
        if [p for some in groups.values() for p in some] != self.data.profiles:
            raise ValueError('the profiles of a group are not together, in the order of the groups')
        files = {self.file_name(name) + '.rs': self.enumeration(name, list(terms.values()), purpose)
                 for name, (terms, purpose) in self.lists.items()}
        modules = [part for token, some in groups.items() for part in self.parts(token, some)]
        for name, profiles in modules:
            files[name + '.rs'] = self.profiles(profiles)
        homes = {}
        for address in self.data.documents:
            homes.setdefault(self.document_home(address), []).append(address)
        files |= {name + '.rs': self.documents(some) for name, some in homes.items()}
        files['mod.rs'] = self.module(modules, homes)
        files['table.rs'] = self.table(modules)
        return {name: HEAD + content for name, content in files.items()}

    @staticmethod
    def file_name(name: str) -> str:
        return re.sub('(?<=[a-z])(?=[A-Z])', '_', name).lower()

    @staticmethod
    def module_name(group: str) -> str:
        return 'profiles_' + group.replace('-', '_')

    @classmethod
    def parts(cls, group: str, profiles: list[Profile]) -> list[tuple[str, list[Profile]]]:
        """The files of a group: more than one if it is large, so that each file stays small."""
        return [(cls.module_name(group) + (f'_{start // 12 + 1}' if start else ''),
                 profiles[start:start + 12]) for start in range(0, len(profiles), 12)]

    def module(self, modules, homes) -> str:
        lines = ['//! Code that `scripts/generate.py` makes from `profiles.ttl`.\n']
        names = sorted(['table'] + [self.file_name(n) for n in self.lists] + [m for m, _ in modules]
                       + list(homes))
        only_drafts = {name for name, some in modules if all(p.is_draft for p in some)}
        only_drafts |= {name for name, some in homes.items() if not any(map(self.is_used, some))}
        lines += [(DRAFT + '\n' if name in only_drafts else '') + f'mod {name};' for name in names]
        lines += ['', 'pub(crate) use table::{BASE, record};']
        lines += [f'pub use {self.file_name(name)}::{name};' for name in self.lists]
        return '\n'.join(lines) + '\n'

    def table(self, modules) -> str:
        """Which profile has which record: the groups one after another."""
        lists = [f'super::{name}::RECORDS' for name, some in modules
                 if any(not p.is_draft for p in some)]
        lists += [f'{DRAFT} super::{name}::DRAFTS' for name, some in modules
                  if any(p.is_draft for p in some)]
        everyone = ', '.join(self.reference(p.iri, 'Profile') for p in self.data.profiles)
        return f'''use crate::{{Profile, record::Record}};

/// The address that our own profiles start with.
pub(crate) const BASE: &str = {text(self.data.base)};

/// The records in the order of their numbers: the drafts of all groups last.
static LISTS: &[&[Record]] = &[{', '.join(lists)}];

/// Every profile, in the order of `profiles.ttl`.
static ALL: &[Profile] = &[{everyone}];

impl Profile {{
    /// All profiles, in the order of the list: by group, and in a group from
    /// general to special. A later version can have more, in another order.
    /// The drafts are there only with the feature `drafts`.
    #[must_use]
    pub const fn all() -> &'static [Self] {{ ALL }}
}}

/// The record with this number. Only `Profile` has these numbers.
pub(crate) fn record(number: u16) -> &'static Record {{
    let mut rest = usize::from(number);
    for list in LISTS {{
        match list.get(rest) {{
            Some(record) => return record,
            None => rest -= list.len(),
        }}
    }}
    unreachable!("every profile has a record")
}}
'''

    def enumeration(self, name: str, terms: list[Term], purpose: str) -> str:
        variants = ''.join(f'/// {doc(t.label)}: {doc(t.definition[0].lower() + t.definition[1:] if t.definition.startswith(("A ", "An ", "The ")) else t.definition)}\n{variant(t.token)},\n'
                           for t in terms)

        def method(does: str, function: str, kind: str, value) -> str:
            arms = ''.join(f'Self::{variant(t.token)} => {value(t)},' for t in terms)
            return (f'/// {does}\n#[must_use]\npub const fn {function}(self) -> {kind} '
                    f'{{ match self {{ {arms} }} }}\n\n')

        methods = method('The name for programs, such as in a file.', 'token', "&'static str",
                         lambda t: text(t.token))
        methods += method('The name for people, in English.', 'label', "&'static str",
                          lambda t: text(t.label))
        methods += method('What it means, in English.', 'definition', "&'static str",
                          lambda t: text(t.definition))
        methods += method('The address of the term.', 'iri', 'Iri',
                          lambda t: f'Iri::new({text(t.iri)})')
        if all(t.homepage for t in terms):
            methods += method('The website.', 'homepage', 'Iri',
                              lambda t: f'Iri::new({text(t.homepage)})')
        if name == 'Publisher':
            methods += method('What sort of publisher this is.', 'kind', 'PublisherKind',
                              lambda t: 'PublisherKind::'
                              + variant(self.data.publisher_kinds[t.kind].token))
        if name == 'OptionSet':
            methods += method('Who gives the options their names.', 'publisher', 'Publisher',
                              lambda t: 'Publisher::'
                              + variant(self.data.publishers[t.kind].token))
        every = ', '.join(f'Self::{variant(t.token)}' for t in terms)
        other = {'Publisher': 'PublisherKind', 'OptionSet': 'Publisher'}.get(name)
        uses = f'use crate::{{Iri, {other}}};' if other else 'use crate::Iri;'
        return f'''{uses}

/// {purpose}
///
/// A later version can have more of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum {name} {{ {variants} }}

impl {name} {{
    /// All of them, in the order of the list.
    #[must_use]
    pub const fn all() -> &'static [Self] {{ &[{every}] }}

    {methods}
}}

impl std::fmt::Display for {name} {{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{ f.pad(self.label()) }}
}}
'''

    def documents(self, addresses: list[str]) -> str:
        date = 'Date, ' if any(self.data.documents[a].date for a in addresses) else ''
        return (f'use crate::{{Access, {date}Publisher, specification::Document}};\n\n'
                + '\n'.join(map(self.document, addresses)))

    def document(self, address: str) -> str:
        d = self.data.documents[address]
        date = [str(int(part)) for part in d.date.split('-')] if d.date else []
        date += [''] * (3 - len(date))
        when = (f'Some(Date::new({date[0]}, {option(date[1])}, {option(date[2])}))'
                if d.date else 'None')
        gate = '' if self.is_used(address) else DRAFT
        return f'''{gate}
pub(super) static {self.document_name(address)}: Document = Document {{
    title: {text(d.title)},
    version: {option(text(d.version) if d.version else '')},
    date: {when},
    publisher: Publisher::{variant(self.data.publishers[d.publisher].token)},
    access: Access::{variant(self.data.accesses[d.access].token)},
}};
'''

    def document_name(self, address: str) -> str:
        """A name from the whole address, so that it stays when others come."""
        address = re.sub(r'^https?://(?:www\.)?', '', address)
        address = re.sub(r'^w3\.org/TR/\d{4}/', '', address)
        return re.sub('[^A-Z0-9]+', '_', address.upper()).strip('_')

    def is_used(self, address: str) -> bool:
        """Whether a profile that is no draft uses the document."""
        return any(p.document == address and not p.is_draft for p in self.data.profiles)

    def reference(self, iri: str, path: str) -> str:
        """The constant of a profile as an item of a list."""
        profile = self.data.by_iri()[iri]
        return (DRAFT + ' ' if profile.is_draft else '') + f'{path}::{constant(profile.token)}'

    def document_home(self, address: str) -> str:
        """The file of the first group that uses it, if possible for a profile that is no draft."""
        users = [p for p in self.data.profiles if p.document == address]
        first = min(users, key=lambda p: p.is_draft)
        return 'documents_' + self.data.groups[first.group].token.replace('-', '_')

    def profiles(self, profiles: list[Profile]) -> str:
        constants, records, drafts = [], [], []
        for p in profiles:
            gate = DRAFT + '\n' if p.is_draft else ''
            constants.append(f'''/// {doc(p.label)}. {doc(p.description)}
{gate}pub const {constant(p.token)}: Self = Self::numbered({self.index[p.iri]});
''')
            (drafts if p.is_draft else records).append(self.record(p))
        used = list(dict.fromkeys(p.document for p in profiles if p.document))
        uses = ['Group', 'Iri', 'Profile', 'Stability', 'Status', 'record::Record']
        if any(p.options for p in profiles):
            uses += ['OptionSet']
        if used:
            uses += ['specification::Specification']
        if any(p.product for p in profiles):
            uses += ['compatibility::{Compatibility, Variant, Version}', 'Product']
        lines = [f'use crate::{{{", ".join(uses)}}};']
        lines += [('' if self.is_used(address) else DRAFT + '\n')
                  + f'use super::{self.document_home(address)}::{self.document_name(address)};'
                  for address in used]
        lines.append('')
        lines.append('impl Profile {\n' + '\n'.join(constants) + '}\n')
        if records:
            lines.append(f'pub(super) static RECORDS: &[Record] = &[{",".join(records)}];')
        if drafts:
            lines.append(f'{DRAFT}\npub(super) static DRAFTS: &[Record] = &[{",".join(drafts)}];')
        return '\n'.join(lines) + '\n'

    def record(self, p: Profile) -> str:
        def many(iris: list[str]) -> str:
            return '&[' + ', '.join(self.reference(iri, 'Profile') for iri in iris) + ']'

        specification = compatibility = ''
        if p.document:
            specification = (f'Specification::new(&{self.document_name(p.document)}, '
                             f'Iri::new({text(p.specification)}))')
        if p.product:
            product = variant(self.data.products[p.product].token)
            mode = option(text(p.variant) if p.variant else '', 'Variant::new({})')
            compatibility = (f'Compatibility::new(Product::{product}, '
                             f'Version::new({text(p.product_version)}), {mode})')
        return f'''Record {{
    token: {text(p.token)},
    iri: Iri::new({text(p.iri)}),
    label: {text(p.label)},
    description: {text(p.description)},
    group: Group::{variant(self.data.groups[p.group].token)},
    status: Status::{variant(self.data.statuses[p.status].token)},
    stability: Stability::{variant(self.data.stabilities[p.stability].token)},
    options: &[{', '.join('OptionSet::' + variant(self.data.option_sets[o].token) for o in p.options)}],
    specification: {option(specification)},
    compatibility: {option(compatibility)},
    is_profile_of: {many(p.is_profile_of)},
    requires: {many(p.requires)},
    parts: {many(p.parts)},
    replaces: {many(p.replaces)},
    close_to: {many(p.close_to)},
}}'''
