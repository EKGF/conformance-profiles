# conformance-profiles

Names for the parts and versions of standards and languages for graphs that a product can be tested against. For RDF
they cover RDF Schema, OWL 2, SPARQL, SHACL, N3, RIF and Datalog, and vocabularies such as SKOS, DCAT, DPROD, PROV, ODRL and FIBO. For property graphs they cover GQL, SQL/PGQ, openCypher,
Gremlin, exchange formats, and languages that a company defines for its product.

"Supports OWL" says little: OWL has five languages and two ways to say what follows. A test, a report and a product
need the same short name for the same thing. This list has such names, with a description, the specification, its
status and how the names relate.

- [The guide](https://ekgf.org/conformance-profiles/): what the standards are for, and how to read a claim
- [All profiles](https://ekgf.org/conformance-profiles/profiles/)
- [How to add a profile](https://ekgf.org/conformance-profiles/guide/add-a-profile/)
- The list for programs: <https://ekgf.org/conformance-profiles/list/profiles.ttl> (Turtle)

## What a profile is

A profile is a named set of rules that a document or a product can follow. It can be a whole standard
(`sparql11-query`), a part of one (`owl2-el`), one version (`rdfs11`) or a way of reasoning (`rdf-entailment`).
Each has:

- a **token**, such as `rdfs11`, for programs. Once it is in a release, a token never changes and never gets another meaning.
- an **address**, such as `https://ekgf.org/conformance-profiles/rdfs11`, with a page about it.
- a **status**: a finished standard, a draft, a report of a community, or something that no standards body defines.
- a **stability**: `stable` or `draft`. The token of a draft can still change, and a release does not have it.
- mostly a **specification**, with its version, date, publisher, and whether you can read it without paying.

Profiles have these relations:

| Relation | Meaning |
| --- | --- |
| is a profile of | A language: every document of this profile is also one of the other. Reasoning: everything that follows under the other also follows under this one. |
| requires | A product needs the other one too. |
| has the parts | It is made of the others. |
| replaces | It takes the place of an older version. |
| is close to | They have much in common, but neither is a profile of the other. |

"Is a profile of" says nothing about what does *not* follow. So a test that something does not follow counts only for
the profile it was written for.

Some profiles have **options**: names that a claim adds, such as the optional features of GQL or the datatypes that a
reasoner recognizes. An option is a
parameter and not a profile of its own. The publisher gives the names, and this list says only where they come from.

## Compatibility profiles

A compatibility profile says what one version of a product does, also where that differs from a standard. The version is
in the token: `compat-owlrl-7.6.2-rdfs` is the RDFS mode of owlrl 7.6.2. It is never a profile of a standard. It only
says which profiles it is close to. Use it to test whether a replacement does the same as the original.

A compatibility profile is no judgement about the product, and its makers have no part in it.

## Use the crate

```rust
use conformance_profiles::{Profile, UnknownProfile};

fn main() -> Result<(), UnknownProfile> {
    let profile: Profile = "rdfs11".parse()?;
    assert_eq!(profile, Profile::RDFS11);
    assert_eq!(profile.label(), "RDFS 1.1");
    assert!(profile.is_same_or_profile_of(Profile::SIMPLE_ENTAILMENT));

    let el = Profile::from_iri("http://www.w3.org/ns/owl-profile/EL")?;
    assert_eq!(el.token(), "owl2-el");

    let copy = Profile::COMPAT_OWLRL_7_6_2_RDFS.compatibility().unwrap();
    assert_eq!(copy.version().as_str(), "7.6.2");

    assert!(Profile::from_token("rdfs99").is_err());
    Ok(())
}
```

The crate has no dependencies. With the feature `serde` a profile is read and written as its token. The feature `drafts` adds
the profiles that are still a draft; they can change or disappear in every version.

`Profile` has a constant for each profile and is not an enum, so that a new profile never breaks your program. The
documentation of the type has the reasons.

## Whose addresses these are

If a publisher already has an address for exactly the same thing, we use that one. These are the W3C's:

- `http://www.w3.org/ns/entailment/`: ways of reasoning
- `http://www.w3.org/ns/owl-profile/`: the languages of OWL 2
- `http://www.w3.org/ns/sparql-service-description#`: SPARQL 1.1 Query, Update and Federated Query
- `http://www.w3.org/ns/shacl/profile/`: the parts of SHACL 1.2
- `http://www.w3.org/ns/odrl/2/core`: the ODRL Core Profile

Addresses that start with `https://ekgf.org/conformance-profiles/` are ours. What the list says about any profile is
our reading of the specification, and not a statement of the W3C, ISO or another publisher.

## Licence

- **The code and the data, such as `profiles.ttl`:** [MIT](https://github.com/EKGF/conformance-profiles/blob/main/LICENSE).
- **The texts: this page, `CONTRIBUTING.md`, `sources.md` and the pages in `docs/`:** [CC BY-SA 4.0](https://github.com/EKGF/conformance-profiles/blob/main/LICENSE-CC-BY-SA-4.0.txt). The examples of code in them are MIT too, so
  you can copy them into your product.
