"""Write the Rust files in src/generated from the data."""
from __future__ import annotations

import re

from profile_data import Data, Profile, Term

HEAD = '// Made from profiles.ttl by scripts/generate.py. Do not change this file.\n\n'
KEYWORDS = {'Self'}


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
            'Access': (data.accesses, 'Whether anyone can read a specification without paying.'),
            'PublisherKind': (data.publisher_kinds, 'What sort of organization or group a publisher is.'),
            'Publisher': (data.publishers, 'Who publishes a specification.'),
            'Product': (data.products, 'The product of a compatibility profile.'),
        }
        self.index = {p.iri: i for i, p in enumerate(data.profiles)}

    def files(self) -> dict[str, str]:
        """The name of each file in src/generated and its text."""
        groups = {g.token: [p for p in self.data.profiles if p.group == g.iri]
                  for g in self.data.groups.values()}
        if [p for some in groups.values() for p in some] != self.data.profiles:
            raise ValueError('the profiles of a group are not together, in the order of the groups')
        files = {self.file_name(name) + '.rs': self.enumeration(name, list(terms.values()), purpose)
                 for name, (terms, purpose) in self.lists.items()}
        modules = [(self.module_name(token), len(profiles)) for token, profiles in groups.items()]
        for token, profiles in groups.items():
            files[self.module_name(token) + '.rs'] = self.profiles(profiles)
        files['mod.rs'] = self.module(modules)
        files['table.rs'] = self.table(modules)
        return {name: HEAD + content for name, content in files.items()}

    @staticmethod
    def file_name(name: str) -> str:
        return re.sub('(?<=[a-z])(?=[A-Z])', '_', name).lower()

    @staticmethod
    def module_name(group: str) -> str:
        return 'profiles_' + group.replace('-', '_')

    def module(self, modules) -> str:
        lines = ['//! Code that `scripts/generate.py` makes from `profiles.ttl`.\n']
        names = sorted(['table'] + [self.file_name(n) for n in self.lists] + [m for m, _ in modules])
        lines += [f'mod {name};' for name in names]
        lines += ['', 'pub(crate) use table::{BASE, record};']
        lines += [f'pub use {self.file_name(name)}::{name};' for name in self.lists]
        return '\n'.join(lines) + '\n'

    def table(self, modules) -> str:
        """Which profile has which record: the groups one after another."""
        arms = [f'super::{name}::RECORDS' for name, _ in modules]
        total = sum(count for _, count in modules)
        return f'''use crate::{{Profile, record::Record}};

/// The address that our own profiles start with.
pub(crate) const BASE: &str = {text(self.data.base)};

/// The records of each group, in the order of the profiles.
static GROUPS: [&[Record]; {len(modules)}] = [{', '.join(arms)}];

/// Every profile, in the order of `profiles.ttl`.
static ALL: [Profile; {total}] = [{', '.join('Profile::' + constant(p.token) for p in self.data.profiles)}];

impl Profile {{
    /// All profiles, in the order of the list: by group, and in a group from
    /// general to special. A later version can have more, in another order.
    #[must_use]
    pub const fn all() -> &'static [Self] {{ &ALL }}
}}

/// The record with this number. Only `Profile` has these numbers.
pub(crate) fn record(number: u16) -> &'static Record {{
    let mut rest = usize::from(number);
    for group in GROUPS {{
        match group.get(rest) {{
            Some(record) => return record,
            None => rest -= group.len(),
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
        every = ', '.join(f'Self::{variant(t.token)}' for t in terms)
        uses = 'use crate::{Iri, PublisherKind};' if name == 'Publisher' else 'use crate::Iri;'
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

    def document(self, address: str) -> str:
        d = self.data.documents[address]
        date = [str(int(part)) for part in d.date.split('-')] if d.date else []
        date += [''] * (3 - len(date))
        when = (f'Some(Date::new({date[0]}, {option(date[1])}, {option(date[2])}))'
                if d.date else 'None')
        return f'''pub(super) static {self.document_name(address)}: Document = Document {{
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

    def document_home(self, address: str) -> str:
        """The first group with a profile that uses the document."""
        first = next(p for p in self.data.profiles if p.document == address)
        return self.module_name(self.data.groups[first.group].token)

    def profiles(self, profiles: list[Profile]) -> str:
        constants, records = [], []
        for p in profiles:
            constants.append(f'''/// {doc(p.label)}. {doc(p.description)}
pub const {constant(p.token)}: Self = Self::numbered({self.index[p.iri]});
''')
            records.append(self.record(p))
        here = self.module_name(self.data.groups[profiles[0].group].token)
        used = list(dict.fromkeys(p.document for p in profiles if p.document))
        own = [address for address in used if self.document_home(address) == here]
        uses = ['Group', 'Iri', 'Profile', 'Status', 'record::Record']
        if own:
            uses += ['Access', 'Publisher', 'specification::Document']
        if any(self.data.documents[address].date for address in own):
            uses += ['Date']
        if used:
            uses += ['specification::Specification']
        if any(p.product for p in profiles):
            uses += ['compatibility::{Compatibility, Variant, Version}', 'Product']
        lines = [f'use crate::{{{", ".join(uses)}}};']
        lines += [f'use super::{self.document_home(address)}::{self.document_name(address)};'
                  for address in used if address not in own]
        lines.append('')
        lines += [self.document(address) for address in own]
        lines.append('impl Profile {\n' + '\n'.join(constants) + '}\n')
        lines.append(f'pub(super) static RECORDS: &[Record] = &[{",".join(records)}];')
        return '\n'.join(lines) + '\n'

    def record(self, p: Profile) -> str:
        def many(iris: list[str]) -> str:
            names = [constant(self.data.by_iri()[iri].token) for iri in iris]
            return '&[' + ', '.join(f'Profile::{name}' for name in names) + ']'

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
    specification: {option(specification)},
    compatibility: {option(compatibility)},
    is_profile_of: {many(p.is_profile_of)},
    requires: {many(p.requires)},
    parts: {many(p.parts)},
    close_to: {many(p.close_to)},
}}'''
