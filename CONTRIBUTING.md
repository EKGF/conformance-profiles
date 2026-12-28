# How to change the list

`profiles.ttl` is the only source. The Rust code in `src/generated` and the pages in `docs/profiles` and
`docs/terms.md` are made from it. You need Rust and Python 3.11 or later.

## Add a profile

1. Look for an address of the publisher that means exactly the same. If there is none, use one of ours: `:<token>`.
2. Choose the token: small letters and digits, with single `-` or `.` between them. Put the version in it if there can
   be more than one. A compatibility profile is `compat-<product>-<version>` with `-<variant>` if the product has modes.
3. Add it to `profiles.ttl` in its group, from general to special. Copy a neighbour and change it.
4. Describe its specification at the end of the file: title, publisher, access, version and date. Read them from the
   text itself, and give the address of that version, not of the latest one.
5. Make it `conf:draft`. Make it `conf:stable` when its specification is finished, the token and the address are settled,
   and somebody needs it: that is for ever.
6. Say `prof:isProfileOf` only if the specification supports it. If it says too much, use `conf:closeTo`.
7. Run `python3 scripts/generate.py`, and commit what it changes.

If a specification has options that a product can choose, do not make a profile for each. Point to an option set with
`conf:options`, and do not copy the publisher's names.

A new publisher, status, group, option set or product is a new term of ours in the same file. The generator refuses a file with a
mistake and says why.

If the publisher's own texts disagree, take no side: leave the relation out and say so in a comment.

## Add text to the page of a profile

The page has the facts. You can add text in `docs/texts/<token>.md`: Markdown without front matter and without a heading of
the first level. It appears between the description and the facts. Write links to other profiles as
`../profiles/<token>.md`. Then run the generator.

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
grapharch build --offline --strict . --output output/grapharch
python3 -B scripts/check_site.py output/grapharch/site
```

The last command checks that every address of ours has a page.

## The website

[GraphArch](https://github.com/EKGF/grapharch) makes the website from this repository. A profile has the address
`<base><token>` and not `<base>#<token>`. GitHub Pages sends `/rdfs11` on to `/rdfs11/`, which is a page of its own. So each profile has a
page that can be found, linked and grow, and the server sees which one is asked for. The part after a `#` never reaches
the server. Our terms are short, so they share the page `terms`.

GitHub Pages cannot answer the same address with Turtle for programs. That is why each page links to
`list/profiles.ttl`.

## Release

A release can only add tokens. Run `python3 scripts/release_tokens.py` before it: it adds the new stable tokens to
`released-tokens.txt`, and a test fails when a token from that file is gone. Nothing can be released
while `Cargo.toml` has `publish = false`.
