"""Every rule about profiles.ttl refuses a file that breaks it."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))

import release_gate
import release_tokens
from pages import Pages
from profile_data import SOURCE, Data, DataError
from rust_source import RustSource
from turtle_subset import Blank, Iri, Literal, Reader, TurtleError

TEXT = SOURCE.read_text(encoding='utf-8')


class Rules(unittest.TestCase):
    def refuse(self, old, new, message):
        self.assertIn(old, TEXT, 'the test no longer fits the file')
        with self.assertRaisesRegex(DataError, message):
            Data(TEXT.replace(old, new, 1))

    def test_the_file_follows_the_rules(self):
        self.assertGreater(len(Data(TEXT).profiles), 0)

    def test_tokens(self):
        for token in ('Rdf11', 'rdf--11', 'rdf 11', 'terms', '-rdf'):
            self.refuse('hasToken "rdf11"', f'hasToken "{token}"', 'cannot be a token')
        self.refuse('hasToken "simple-entailment"', 'hasToken "rdf11"', 'twice')
        self.refuse('hasToken "rdf11"', 'hasToken "rdf11-x"', 'does not end in its token')
        self.refuse('hasToken "rdf11"^^xsd:token', 'hasToken "rdf11"', 'not an xsd:token')
        self.refuse('hasToken "simple-entailment"', 'hasToken "compat-owlrl-7.6-2-rdfs"',
                    'without a product|differ only')

    def test_relations(self):
        self.refuse('prof:isProfileOf :rdf12-basic ;', 'prof:isProfileOf :rdf13 ;', 'not described')
        self.refuse('prof:isProfileOf :rdf12-basic ;', 'prof:isProfileOf :rdf11 ;', 'with itself')
        self.refuse('hasToken "rdf12"^^xsd:token ;',
                    'hasToken "rdf12"^^xsd:token ; prof:isProfileOf :rdf11 ;', 'circle')
        self.refuse('hasToken "shacl12-core"^^xsd:token ;',
                    'hasToken "shacl12-core"^^xsd:token ; dct:requires shp:sparql ;', 'circle')

    def test_groups_are_in_order(self):
        self.refuse('conf:position 2 ;', 'conf:position 3 ;', 'positions')

    def test_groups_are_in_a_family(self):
        self.refuse('    skos:broader conf:family-owl ;\n', '', 'not described')
        self.refuse('skos:broader conf:family-n3 ;', 'skos:broader conf:family-owl ;', 'without a group')

    def test_families_of_the_registry(self):
        syntax = 'artgov:inFamily <urn:uuid:b23d1ccd-fcd0-49d4-8e04-92bd15857031>'
        owl = 'artgov:inFamily <urn:uuid:5baa5159-edc5-4688-9c7e-266da4b1f476>'
        self.refuse(f'    {syntax} ;\n', '', 'rdf11-turtle is of the W3C and has no')
        self.refuse(syntax, owl, 'in two groups')
        self.refuse(syntax, 'artgov:inFamily <urn:uuid:0>', 'not described')
        self.refuse('a artgov:Family ;\n    rdfs:label "RDF serialization formats"',
                    'a artgov:Family ;\n    rdfs:label "RDF syntaxes"', 'another name')

    def test_drafts(self):
        self.refuse('    conf:stability conf:stable ;\n', '', '0 values')
        # rdfs is a profile of simple-entailment through rdf-entailment.
        at = TEXT.index('hasToken "rdf-entailment"')
        text = TEXT[:at] + TEXT[at:].replace('conf:stability conf:stable', 'conf:stability conf:draft', 1)
        with self.assertRaisesRegex(DataError, 'only through a draft'):
            Data(text)

    def test_close_is_said_once(self):
        self.refuse('hasToken "rdfs11"^^xsd:token ;',
                    'hasToken "rdfs11"^^xsd:token ; conf:closeTo :compat-owlrl-7.6.2-rdfs ;',
                    'at one side only')

    def test_the_status_agrees_with_the_address(self):
        family = '    artgov:inFamily <urn:uuid:1f5b7c60-8846-4de2-a94b-6df3062c05a7> ;\n'
        self.refuse(f'{family}    conf:status conf:recommendation',
                    f'{family}    conf:status conf:working-draft',
                    'the address says REC')

    def test_specifications(self):
        self.refuse('dct:issued "2014-02-25"^^xsd:date', 'dct:issued "2014-02-26"^^xsd:date',
                    'does not agree with the date')
        self.refuse('dct:issued "2014-02-25"^^xsd:date', 'dct:issued "2014"^^xsd:date', 'the date')
        self.refuse('    conf:access conf:free ;\n', '', '0 values')
        self.refuse('    conf:access conf:free ;\n', '    conf:access conf:cheap ;\n',
                    'not described')
        with self.assertRaisesRegex(DataError, 'no profile uses'):
            Data(TEXT + '<https://example.org/x> dct:title "X"@en ; '
                        'dct:publisher conf:publisher-w3c ; conf:access conf:free .')

    def test_compatibility_profiles(self):
        self.refuse('conf:productVersion "7.6.2"', 'conf:productVersion "7.6.3"', 'is not compat-')
        self.refuse('conf:productVersion "7.6.2"', 'conf:productVersion "new"', 'not a version')
        self.refuse('conf:closeTo :rdfs11 ;', 'prof:isProfileOf :rdfs11 ;',
                    'cannot be a profile of the standard')
        self.refuse('    conf:product conf:product-owlrl ;\n', '', 'without a product')

    def test_the_data_is_not_tied_to_the_w3c(self):
        data = Data(TEXT + '''
            conf:publisher-example-body a foaf:Agent ; rdfs:label "Example"@en ; skos:definition "A publisher."@en ;
                conf:publisherKind conf:standards-organization .
            <https://example.org/standard/1> dct:title "A language"@en ; dct:issued "2024-04"^^xsd:gYearMonth ;
                dct:publisher conf:publisher-example-body ; conf:access conf:paid .
            conf:group-graphs a skos:Concept ; skos:prefLabel "Graphs"@en ; skos:definition "Other graphs."@en ;
                skos:inScheme conf:groups ; conf:position 27 ;
                skos:broader conf:family-property-graphs .
            :language-2024 a prof:Profile ; prof:hasToken "language-2024"^^xsd:token ; rdfs:label "Language"@en ;
                dct:description "A language."@en ; conf:group conf:group-graphs ;
                conf:status conf:international-standard ; conf:stability conf:stable ;
                conf:closeTo sd:SPARQL11Query ;
                prof:hasResource [ prof:hasRole role:specification ;
                    prof:hasArtifact <https://example.org/standard/1> ] .''')
        files = RustSource(data).files()
        self.assertIn('Publisher::ExampleBody', files['documents_graphs.rs'])
        self.assertIn('close_to: &[Profile::SPARQL11_QUERY]', files['profiles_graphs.rs'])
        self.assertIn('| [Example](terms.md#publisher-example-body) |',
                      Pages(data, {}).files()['profiles/README.md'])

    def test_something_unknown(self):
        self.refuse('conf:status conf:recommendation ;',
                    'conf:status conf:recommendation ; dct:language "en" ;', 'unexpected property')
        with self.assertRaisesRegex(DataError, 'not a profile'):
            Data(TEXT + '<https://example.org/x> a prof:Thing .')

    def test_the_base_is_in_one_place(self):
        # The address of the repository also has the name in it, and is not the base.
        self.assertEqual(TEXT.count('ekgf.org/conformance-profiles'), 1)
        data = Data(TEXT.replace('https://ekgf.org/conformance-profiles/',
                                 'https://example.org/p/'))
        self.assertEqual(data.base, 'https://example.org/p/')
        made = str(RustSource(data).files()) + str(Pages(data, {}).files())
        self.assertNotIn('ekgf.org/conformance-profiles', made)
        self.assertIn('https://example.org/p/rdfs11', made)

    def test_names_of_rust_files_stay_small(self):
        for path in (ROOT / 'src').rglob('*.rs'):
            lines = path.read_text(encoding='utf-8').count('\n')
            self.assertLessEqual(lines, 400, path.name)


class Texts(unittest.TestCase):
    def test_a_text_is_in_the_page(self):
        page = Pages(Data(TEXT), {'rdfs11': '## More\n\nHello.\n'}).files()['profiles/rdfs/rdfs11.md']
        self.assertLess(page.index('Hello.'), page.index('## Facts'))

    def test_a_wrong_text_is_refused(self):
        for texts in ({'nothing': 'x'}, {'rdfs11': '# Title'}, {'rdfs11': '---\na: b\n---'},
                      {'rdfs11': ' \n'}):
            with self.assertRaises(DataError):
                Pages(Data(TEXT), texts)

    def test_every_profile_has_a_page(self):
        data = Data(TEXT)
        pages = Pages(data, {})
        files = pages.files()
        for profile in data.profiles:
            page = files[pages.links.pages[profile.token]]
            self.assertIn(f'permalink: /{profile.token}/\n', page)


class Turtle(unittest.TestCase):
    def test_it_reads(self):
        reader = Reader('@base <http://a/b/> . @prefix c: <t#> .\n'
                        '<> c:p "x \\"y\\""@en , 12 ; a c:q.r . # end\n'
                        'c:s c:p [ c:p "1"^^c:t ] .')
        self.assertEqual(reader.triples[0][2], Literal('x "y"', 'http://www.w3.org/1999/02/'
                                                       '22-rdf-syntax-ns#langString', 'en'))
        self.assertEqual(reader.triples[1][2].value, '12')
        self.assertEqual(reader.triples[2][2], Iri('http://a/b/t#q.r'))
        self.assertEqual(reader.triples[3], (Blank(0), Iri('http://a/b/t#p'),
                                             Literal('1', 'http://a/b/t#t')))

    def test_it_refuses_the_rest(self):
        for text in ('<a> <b> <c> .', '<http://a> <http://b> 1.5 .', '<http://a> <http://b> true .',
                     '<http://a> <http://b> (1) .', "<http://a> <http://b> 'x' .",
                     '<http://a> <http://b> "a\\nb" .', '<http://a> <http://b> """x""" .',
                     '<http://a> x:b 1 .', '<http://a> <http://b> 1', '_:a <http://b> 1 .',
                     '<http://a> <http://b> 1 , 1 .', '<http://a> <http://b> 1 ; .'):
            with self.assertRaises(TurtleError, msg=text):
                Reader(text)


class ReleasedTokens(unittest.TestCase):
    def test_it_only_adds(self):
        self.assertEqual(release_tokens.merged('# x\nb 2\n', {'b': '2', 'a': '1'}),
                         '# x\na 1\nb 2\n')
        for profiles in ({'a': '1'}, {'b': '3'}):
            with self.assertRaisesRegex(ValueError, 'is gone'):
                release_tokens.merged('b 2\n', profiles)

    def test_only_an_explicit_registry_opens_the_gate(self):
        self.assertTrue(release_gate.is_open('[package]\npublish = ["crates-io"]'))
        for line in ('', 'publish = false', 'publish = true', 'publish = []'):
            self.assertFalse(release_gate.is_open('[package]\n' + line), line)


if __name__ == '__main__':
    unittest.main()
