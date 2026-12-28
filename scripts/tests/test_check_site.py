"""The check of the website sees each thing that can be missing."""
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))

from check_site import problems
from profile_data import SOURCE, Data


class CheckSite(unittest.TestCase):
    def setUp(self):
        self.data = Data.load()
        self.site = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.site)
        link = '<a href="../list/profiles.ttl">data</a>'
        self.write('index.html', 'home')
        for profile in self.data.profiles:
            self.write(f'{profile.token}/index.html', f'<code>{profile.token}</code> {link}')
        self.write('terms/index.html', link + ''.join(
            f'<a id="{local}"></a>' for local in self.data.own_terms()))
        self.write('list/profiles.ttl', '')
        (self.site / 'list/profiles.ttl').write_bytes(SOURCE.read_bytes())

    def write(self, name, text):
        path = self.site / name
        path.parent.mkdir(exist_ok=True)
        path.write_text(text, encoding='utf-8')

    def expect(self, message):
        self.assertRegex('\n'.join(problems(self.site, self.data)), message)

    def test_a_complete_site(self):
        self.assertEqual(problems(self.site, self.data), [])

    def test_missing_pages(self):
        for name, message in [('rdfs11/index.html', 'rdfs11: no page'),
                              ('terms/index.html', 'terms#status: no page'),
                              ('list/profiles.ttl', 'no file'),
                              ('index.html', 'no page')]:
            path = self.site / name
            kept = path.read_bytes()
            path.unlink()
            self.expect(message)
            path.write_bytes(kept)

    def test_wrong_pages(self):
        good = (self.site / 'rdfs11/index.html').read_text(encoding='utf-8')
        self.write('rdfs11/index.html', '<code>rdfs11</code>')
        self.expect('rdfs11: the page has no link')
        self.write('rdfs11/index.html', good.replace('rdfs11', 'rdfs'))
        self.expect('does not have the token')
        self.write('rdfs11/index.html', '<meta http-equiv="refresh" content="0">' + good)
        self.expect('only sends the reader on')
        self.write('list/profiles.ttl', 'old')
        self.expect('not the same')

    def test_wrong_names_of_terms(self):
        page = self.site / 'terms/index.html'
        text = page.read_text(encoding='utf-8')
        page.write_text(text.replace('id="closeTo"', 'id="closeto"'), encoding='utf-8')
        self.expect('terms#closeTo: 0 places')
        page.write_text(text + '<p id="status">', encoding='utf-8')
        self.expect('terms#status: 2 places')


if __name__ == '__main__':
    unittest.main()
