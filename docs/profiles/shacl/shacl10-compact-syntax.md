---
title: "SHACL Compact Syntax"
nav_order: 5
permalink: /shacl10-compact-syntax/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/shacl10-compact-syntax"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# SHACL Compact Syntax

Shapes in Turtle are long. This is a shorter way to write them:

```text
shape ex:ShopShape -> ex:Shop {
    ex:name xsd:string [1..1] .
}
```

*Every shop has exactly one name, which is a text.* It covers a part of [`shacl10-core`](shacl10-core.md). A tool can translate it to ordinary shapes.

It is a draft of a community, not a standard. A new version for SHACL 1.2 was planned, but on 28 December 2026 the working group's page lists it as abandoned. More on the page [SHACL](../../families/shacl.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | A short text form for a part of SHACL Core. Started by the W3C working group and continued by the SHACL Community Group. The working group lists a version for SHACL 1.2 as abandoned. |
| **Token** | `shacl10-compact-syntax` |
| **Address** | `https://ekgf.org/conformance-profiles/shacl10-compact-syntax` |
| **Family** | [SHACL](../../families/shacl.md) |
| **Group** | [SHACL 1.0](../../terms.md#group-shacl10) |
| **Status** | [Community Group report](../../terms.md#community-group-report) |
| **Token is** | [draft](../../terms.md#draft) |
| **Specification** | [SHACL Compact Syntax](https://w3c.github.io/shacl/shacl-compact-syntax/) (2018-01-09) |
| **Publisher** | [W3C SHACL Community Group](../../terms.md#publisher-shacl-community-group) |
| **Access** | [free](../../terms.md#free) |
| **Also close to it** | [SHACL 1.2 Compact Syntax](../shacl/shacl12-compact-syntax.md) |
| **Tests** | <https://github.com/w3c/data-shapes/tree/gh-pages/shacl-compact-syntax/tests> |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
