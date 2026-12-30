"""The pages that people write say the same as profiles.ttl and sources.md."""
import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))

from links import Links
from profile_data import RESERVED, SOURCE, Data, DataError

DOCS = ROOT / 'docs'
MONTHS = ('January February March April May June July August September October November '
          'December').split()
DATE = re.compile(rf'\b(?:(\d{{1,2}}) )?({"|".join(MONTHS)}) (\d{{4}})\b')
# The page, the start of a row, the column, and the profiles whose tests it counts together.
COUNTS = [
    ('families/rdf.md', 'Turtle', 1, 'rdf11-turtle'), ('families/rdf.md', 'Turtle', 2, 'rdf12-turtle'),
    ('families/rdf.md', 'TriG', 1, 'rdf11-trig'), ('families/rdf.md', 'TriG', 2, 'rdf12-trig'),
    ('families/rdf.md', 'N-Triples', 1, 'rdf11-n-triples'),
    ('families/rdf.md', 'N-Triples', 2, 'rdf12-n-triples'),
    ('families/rdf.md', 'N-Quads', 1, 'rdf11-n-quads'), ('families/rdf.md', 'N-Quads', 2, 'rdf12-n-quads'),
    ('families/rdf.md', 'RDF/XML', 1, 'rdf11-xml'), ('families/rdf.md', 'RDF/XML', 2, 'rdf12-xml'),
    ('families/shacl.md', 'Core', 1, 'shacl10-core'), ('families/shacl.md', 'Core', 2, 'shacl12-core'),
    ('families/shacl.md', 'SPARQL', 1, 'shacl10-sparql'),
    ('families/shacl.md', 'SPARQL', 2, 'shacl12-sparql'),
    ('families/shacl.md', '– validation', 2, 'shacl12-sparql-validation'),
    ('families/shacl.md', '– node expressions', 2, 'shacl12-sparql-node-expr'),
    ('families/shacl.md', '– functions', 2, 'shacl12-sparql-functions'),
    ('families/shacl.md', 'Node expressions', 2, 'shacl12-node-expr'),
    ('families/shacl.md', 'Inference rules', 2, 'shacl12-inference-rules'),
    ('families/shacl.md', 'User interfaces', 2, 'shacl12-ui'),
]
RDF11 = 'rdf11-turtle rdf11-trig rdf11-n-triples rdf11-n-quads rdf11-xml'
RDFS11 = 'rdf11-simple-entailment rdf11-rdf-entailment rdfs11'
SHACL12 = 'shacl12-core shacl12-sparql shacl12-node-expr shacl12-inference-rules shacl12-ui'
# The page, a sentence with # for the number, and the profiles.
SENTENCES = [
    ('families/rdfs.md', 'we counted # for RDF 1.1', RDFS11),
    ('families/rdfs.md', 'and # for RDF 1.2', RDFS11.replace('11', '12')),
    ('families/rdf.md', 'its own tests, # in total', 'json-ld11-api'),
    ('families/sparql.md', 'we counted # new tests', 'sparql12-query sparql12-update'),
    ('families/shacl.md', 'The compact syntax has # pairs', 'shacl12-compact-syntax'),
    ('families/rules.md', '# cases in w3c/data-shapes', 'sparql12-rl'),
    ('families/rules.md', '# approved cases', 'rif-core'),
    ('families/owl.md', '# for DL', 'owl2-dl'), ('families/owl.md', '# for EL', 'owl2-el'),
    ('families/owl.md', '# for QL', 'owl2-ql'), ('families/owl.md', '# for RL', 'owl2-rl'),
    ('families/owl.md', 'archive with # approved tests', 'owl2-full'),
    ('families/property-graphs.md', '# scenarios for 3.8.3', 'gremlin-3.8'),
    ('guide/what-tests-say.md', '# for 1.1, and 351 more', RDF11),
    ('guide/what-tests-say.md', '993 for 1.1, and # more for 1.2', RDF11.replace('11', '12')),
    ('guide/what-tests-say.md', '# for 1.1, 29 for 1.2', RDFS11),
    ('guide/what-tests-say.md', '48 for 1.1, # for 1.2', RDFS11.replace('11', '12')),
    ('guide/what-tests-say.md', 'Hundreds for 1.1, and # more', 'sparql12-query sparql12-update'),
    ('guide/what-tests-say.md', 'w3c/json-ld-api | #', 'json-ld11-api'),
    ('guide/what-tests-say.md', "W3C's archive | # approved", 'owl2-full'),
    ('guide/what-tests-say.md', '# for 1.0, 609', 'shacl10-core shacl10-sparql'),
    ('guide/what-tests-say.md', '# for the drafts of 1.2', SHACL12),
    ('guide/what-tests-say.md', 'the same | # |', 'sparql12-rl'),
    ('guide/what-tests-say.md', "W3C's archive | # |", 'rif-core'),
]


def text_of(page: str) -> str:
    """The text of a page without the addresses of its links."""
    return re.sub(r'\[([^\]]*)\]\([^)]*\)', r'\1', (DOCS / page).read_text(encoding='utf-8'))


def cells(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip('|').split('|')]


class Guide(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = Data.load()
        cls.sources = (ROOT / 'sources.md').read_text(encoding='utf-8')
        cls.by_token = {p.token: p for p in cls.data.profiles}
        cls.pages = [path.relative_to(DOCS).as_posix() for path in sorted(DOCS.rglob('*.md'))
                     if path.relative_to(DOCS).parts[0] not in ('profiles', 'terms.md')]

    def date_of(self, token: str) -> str:
        return self.data.documents[self.by_token[token].document].date

    def count_of(self, tokens: str) -> int:
        """The number that the notes about the tests begin with, for some profiles together."""
        found = [re.match(r'(?:all )?(\d+) (?:approved |scenarios|cases)', test.note)
                 for token in tokens.split() for test in self.by_token[token].tests]
        self.assertTrue(found and all(found), tokens)
        return sum(int(match[1]) for match in found)

    def test_the_pages_cannot_be_tokens(self):
        roots = {re.search(r'(?m)^permalink: /([^/\n]*)', (DOCS / page).read_text(encoding='utf-8'))[1]
                 for page in self.pages if not page.startswith('texts/')}
        self.assertLessEqual(roots - {''}, RESERVED)
        self.assertLessEqual({'choose', 'families', 'guide'}, roots)
        for name in roots - {''}:
            text = SOURCE.read_text(encoding='utf-8').replace('hasToken "rdf11"', f'hasToken "{name}"')
            with self.assertRaisesRegex(DataError, 'cannot be a token'):
                Data(text)

    def test_every_family_has_its_page(self):
        overview = text_of('families/README.md')
        places = []
        for family in self.data.families.values():
            page = (DOCS / 'families' / f'{family.token}.md').read_text(encoding='utf-8')
            self.assertTrue(f'\ntitle: {family.label}\n' in page, family.label)
            places.append(int(re.search(r'(?m)^nav_order: (\d+)$', page)[1]))
            row = f'| {family.label} | {family.definition.removesuffix(".")} |\n'
            self.assertTrue(row in overview, row)
        self.assertEqual(places, sorted(set(places)))

    def test_every_profile_has_a_text(self):
        self.assertEqual({path.stem for path in (DOCS / 'texts').glob('*.md')} - {'README'},
                         set(self.by_token))

    def test_every_profile_is_on_the_page_of_its_family(self):
        links, missing = Links(self.data), []
        for profile in self.data.profiles:
            page = f'families/{self.data.family_of(profile).token}.md'
            text = (DOCS / page).read_text(encoding='utf-8')
            if re.match(r'graphson-[23]', profile.token):
                continue  # "graphson-1.0 to graphson-4.0"
            if f']({links.to(profile.token, "families")})' not in text:
                missing.append(f'{page}: {profile.token}')
        self.assertEqual(missing, [])

    def test_a_link_to_a_profile_shows_its_token(self):
        for page in self.pages:
            for name, token in re.findall(r'\[([^\]]*)\]\([^)]*profiles/[a-z0-9-]+/([^/)]+)\.md\)',
                                          (DOCS / page).read_text(encoding='utf-8')):
                self.assertEqual(name, f'`{token}`', page)

    def test_dates_have_a_source(self):
        known = {doc.date for doc in self.data.documents.values()}
        known |= set(re.findall(r'\b\d{4}-\d\d(?:-\d\d)?\b', self.sources))
        known |= {date[:7] for date in known}
        for page in self.pages:
            for day, month, year in DATE.findall(text_of(page)):
                date = f'{year}-{MONTHS.index(month) + 1:02}' + (f'-{int(day):02}' if day else '')
                self.assertIn(date, known | {'2026-12-28'}, f'{page}: {day} {month} {year}')

    def test_the_date_beside_a_token_is_that_of_its_specification(self):
        checked = 0
        for page in self.pages:
            for line in text_of(page).split('\n'):
                tokens = [t for t in re.findall(r'`([a-z0-9.-]+)`', line) if t in self.by_token]
                dates = [d for d in DATE.findall(line) if d != ('28', 'December', '2026')]
                if line.startswith('|') and len(tokens) == 1 and len(dates) == 1 and dates[0][0]:
                    day, month, year = dates[0]
                    wanted = self.date_of(tokens[0])
                    self.assertEqual(f'{year}-{MONTHS.index(month) + 1:02}-{int(day):02}', wanted,
                                     f'{page}: {line}')
                    checked += 1
        self.assertGreater(checked, 8)

    def test_the_sources_have_the_same_versions(self):
        for address in self.data.documents:
            if 'www.w3.org/TR/' in address:
                self.assertIn(f'<{address}>', self.sources)

    def test_numbers_of_tests(self):
        for page, start, column, tokens in COUNTS:
            rows = [cells(line) for line in text_of(page).split('\n') if line.startswith('|')]
            numbers = [row[column] for row in rows if row[0] == start and len(row) > column
                       and re.fullmatch(r'[\d,]+', row[column])]
            self.assertEqual(numbers, [str(self.count_of(tokens))], f'{page}: {start}')
        for page, sentence, tokens in SENTENCES:
            pattern = re.escape(sentence).replace(r'\#', r'([\d,]+)')
            found = {number.replace(',', '') for number in re.findall(pattern, text_of(page))}
            self.assertEqual(found, {str(self.count_of(tokens))}, f'{page}: {sentence}')

    def test_drawings_have_the_relations_of_the_data(self):
        for name, relation, count in [('rdf-versions', 'is_profile_of', 2), ('steps-of-meaning', 'is_profile_of', 3),
                                      ('owl-sizes', 'is_profile_of', 4), ('smaller-inside-larger', 'is_profile_of', 1),
                                      ('shacl-parts', 'requires', 4)]:
            drawing = (DOCS / 'diagrams' / f'{name}.typ').read_text(encoding='utf-8')
            arrows = re.findall(r'\bfrom: "([^"]+)", to: "([^"]+)"', drawing)
            self.assertEqual(len(arrows), count, name)
            for first, second in arrows:
                self.assertIn(self.by_token[second].iri, getattr(self.by_token[first], relation),
                              f'{name}: {first} --> {second}')
            for token, target in re.findall(r'(?m)^ +"([^"]+)": \(.* to: "/([^"]+)/"\),$', drawing):
                self.assertEqual(token, target, name)

    def test_every_drawing_has_its_four_versions(self):
        folder = DOCS / 'diagrams'
        versions = {f'{width}-{colours}' for width in ('wide', 'narrow') for colours in ('light', 'dark')}
        found: dict[str, set[str]] = {}
        for path in folder.glob('*-*-*.typ'):
            name, width, colours = path.stem.rsplit('-', 2)
            if f'{width}-{colours}' in versions:
                found.setdefault(name, set()).add(f'{width}-{colours}')
        self.assertEqual({name for name, has in found.items() if has != versions}, set())
        self.assertEqual({path.stem for path in folder.glob('*.typ')} - {'style', 'network'}
                         - {f'{name}-{version}' for name in found for version in versions}, set(found))
        used = [match for page in self.pages for match in
                re.findall(r'\((?:\.\./)*diagrams/([a-z-]+)\.typ "grapharch:interactive-svg;only-(\w+);(\w+)"\)',
                           (DOCS / page).read_text(encoding='utf-8'))]
        self.assertEqual({file for file, _, _ in used}, {f'{name}-{version}' for name in found for version in versions})
        for file, colours, width in used:
            self.assertTrue(file.endswith(f'-{width}-{colours}'), file)

    def test_no_page_has_another_kind_of_drawing(self):
        self.assertEqual([page for page in self.pages
                          if '```mermaid' in (DOCS / page).read_text(encoding='utf-8')], [])


class TokenLinks(unittest.TestCase):
    def setUp(self):
        self.links = Links(Data.load())

    def test_a_token_becomes_a_link(self):
        link = '[`rdfs11`](../profiles/rdfs/rdfs11.md)'
        for text in ('`rdfs11`', '[`rdfs11`](old.md)', link):
            self.assertEqual(self.links.filled_in('guide/x.md', text), link)
        self.assertEqual(self.links.filled_in('x.md', '`rdfs11`'), '[`rdfs11`](profiles/rdfs/rdfs11.md)')

    def test_the_rest_stays(self):
        for text in ('---\na: `rdfs11`\n---', '# `rdfs11`', '```\n`rdfs11`\n```', '`SELECT`',
                     '[`rdfs11`](https://example.org/)'):
            self.assertEqual(self.links.filled_in('x.md', text), text)
        self.assertEqual(self.links.filled_in('texts/rdfs11.md', '`rdfs11`'), '`rdfs11`')

    def test_links_move_with_a_text(self):
        self.assertEqual(Links.moved('[a](../families/x.md#y) [b](https://a/b) [c](#d)', 'texts',
                                     'profiles/rdfs'),
                         '[a](../../families/x.md#y) [b](https://a/b) [c](#d)')


if __name__ == '__main__':
    unittest.main()
