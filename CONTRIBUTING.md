# How to change the list

`profiles.ttl` is the only source. The Rust code in `src/generated` and the pages in `docs/profiles`
are made from it. All other pages in `docs` are written by hand. You need Rust and Python 3.11 or later.

## Add a profile

[How to add a profile](https://ekgf.org/conformance-profiles/guide/add-a-profile/) says when something deserves a profile, and
which facts it needs. These are the technical steps.

1. Look for an address of the publisher that means exactly the same. If there is none, use one of ours: `:<token>`.
2. Choose the token: small letters and digits, with single `-` or `.` between them. Put the version in it if there can
   be more than one. A compatibility profile is `compat-<product>-<version>` with `-<variant>` if the product has modes.
3. Add it to `profiles.ttl` in its group, from general to special. Copy a neighbour and change it.
4. Describe its specification at the end of the file: title, publisher, access, version and date. Read them from the
   text itself, and give the address of that version, not of the latest one.
5. Make it `conf:draft`. Make it `conf:stable` when its specification is finished, the token and the address are settled,
   and somebody needs it: that is for ever.
6. Say `prof:isProfileOf` only if the specification supports it. If it says too much, use `conf:closeTo`.
7. Say `prof:hasRole role:validation` for the tests, and in the note how many there are, and on which day you counted.
8. Write a short text for its page in `docs/texts/<token>.md`, and name it on the page of its family in `docs/families`.
9. Run `python3 scripts/generate.py`, and commit what it changes.

If a specification has options that a product can choose, do not make a profile for each. Point to an option set with
`conf:options`, and do not copy the publisher's names.

A new family, publisher, status, group, option set or product is a new term of ours in the same file. The generator refuses a file with a
mistake and says why.

If the publisher's own texts disagree, take no side: leave the relation out and say so in a comment.

## Families of the registry

The EKGF registers families of ontologies and specifications in
[EKGF/ekg-ontologies](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl). The groups here follow them:

- Every profile of the W3C has `artgov:inFamily` with a family of that registry. Profiles of others have it if there is a family.
- A family is one group here, with the same name. A family has all versions of a standard.
- Reports of W3C community groups are not standards of the W3C, so they have no family of the W3C.

To add, rename or remove a family, change both repositories, the registry first. The workflow `registry.yml` compares them on
every pull request and every day. The chapters of the guide (`conf:family-...`) are larger, and are not in the registry.

## Change the guide

- `docs/index.md` is the start page. The guide is in `docs/choose.md`, `docs/families` and `docs/guide`.
- `docs/texts/<token>.md` is the text on the page of a profile, above the facts: Markdown without front matter and without
  a heading of the first level. Every profile has one.
- To link to a profile, only write its token between backticks: the generator makes the link. It also corrects the links when
  a profile goes to another family.
- `sources.md` says where the statements were checked. It is not on the website. Add your source there.
- A number or a state that can change needs its date beside it.

Tests compare the pages with `profiles.ttl` and `sources.md`: dates, numbers of tests, drawings, and whether every profile is on
the page of its family. If you count tests again, change the note in `profiles.ttl` and the test says which pages to change.

## Change a drawing

All drawings are in `docs/diagrams`, made with [Fletcher](https://typst.app/universe/package/fletcher/) in
[Typst](https://typst.app/). `style.typ` has the colours and the cards, and `network.typ` puts cards and arrows in their
places. Each drawing has a file that says what is in it, such as `owl-sizes.typ`. The files that end in `-light` or `-dark`
choose the colours and the layout: `wide` for a computer, `narrow` for a phone. A new drawing needs all four.

If an arrow means a relation between profiles, use their tokens as the names of the cards. A test then compares the arrows with
`profiles.ttl`: add the drawing to the list in `scripts/tests/test_guide.py`.

Every box is a link. Write the address on the website, such as `/families/owl/`, and not the name of the file. If a box says
something else, change the text beside the picture in the Markdown page too: that is what a screen reader reads.

To look at a drawing: `typst watch docs/diagrams/rdf-world-wide-light.typ output/drawing.pdf`. To build the website, GraphArch
needs the Typst packages in a folder:

```sh
export GRAPHARCH_TYPST_PACKAGES="$PWD/output/typst-packages"
mkdir -p "$GRAPHARCH_TYPST_PACKAGES"
typst compile --package-cache-path "$GRAPHARCH_TYPST_PACKAGES" docs/diagrams/rdf-world-wide-light.typ output/drawing.svg
```

## Change the address

The first `@base` line in `profiles.ttl` has it, and nothing else decides it. The generator puts it in the code, the pages and
the settings of the website, and lists the texts by hand that still have the old one.

## Test

```sh
cargo clippy --lib --tests --all-features -- -D warnings
cargo test --all-features
cargo test
python3 -B -m unittest discover -s scripts/tests
uv run scripts/compare_with_rdflib.py
uv run scripts/compare_with_registry.py
grapharch build --offline --strict . --output output/grapharch
python3 -B scripts/check_site.py output/grapharch/site
```

The last command checks that every address of ours has a page.

## The website

[GraphArch](https://github.com/EKGF/grapharch) makes the website from this repository. A profile has the address
`<base><token>` and not `<base>#<token>`. GitHub Pages sends `/rdfs11` on to `/rdfs11/`, which is a page of its own. So each profile has a
page that can be found, linked and grow, and the server sees which one is asked for. The part after a `#` never reaches
the server. Our terms are short, so they share the page `terms`. It is not in the menu, but it must stay: the addresses of the terms lead to it.

GitHub Pages cannot answer the same address with Turtle for programs. That is why each page links to
`list/profiles.ttl`.

## Release

A release can only add tokens. Run `python3 scripts/release_tokens.py` before it: it adds the new stable tokens to
`released-tokens.txt`, and a test fails when a token from that file is gone. Nothing can be released
while `Cargo.toml` has `publish = false`. That is the gate.

With an open gate every push to `main` that passes CI becomes the next patch release, without a stored key: crates.io trusts
the workflow `release.yml` of this repository. It does that only for a crate that exists. So an owner does this once:

1. Make the repository `EKGF/conformance-profiles`, push `main`, and set Pages to "GitHub Actions". Make the environments
   `github-pages` and `crates-io`, both only for `main`. The rules of `main` must allow the release workflow to add its
   signed commit with the version.
2. On a branch: run `release_tokens.py`, set `version = "0.0.1"` and `publish = ["crates-io"]`, and commit. Then run
   `cargo publish` with your own key of crates.io, and push the tag `v0.0.1`.
3. On crates.io, in the settings of the crate, add a trusted publisher: owner `EKGF`, repository `conformance-profiles`,
   workflow `release.yml`, environment `crates-io`. Remove your key, and add a second owner to the crate.
4. Merge the branch. The workflow then releases 0.0.2, and shows that it works.
