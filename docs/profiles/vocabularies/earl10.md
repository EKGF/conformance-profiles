---
title: "EARL 1.0"
nav_order: 11
permalink: /earl10/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/earl10"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# EARL 1.0

EARL is for results of tests: *who* tested *what*, with *which test*, and what the outcome was. It comes from the people who test whether websites are accessible, and W3C groups also use it for reports about RDF software.

```turtle
[] a earl:Assertion ;
    earl:assertedBy ex:ada ;
    earl:subject ex:example-store ;
    earl:test ex:test-12 ;
    earl:result [ a earl:TestResult ; earl:outcome earl:passed ] .
```

The conditions are in a second text, the [Developer Guide](https://www.w3.org/TR/2017/NOTE-EARL10-Guide-20170202/). For example, each assertion has exactly one tester, one thing that was tested and one test. Programs exchange the reports as RDF/XML, it says. Many reports that you find are in Turtle.

EARL is a Note of W3C of 2 February 2017, and not a standard: there were not enough programs that used it. [What a test suite says](../../guide/what-tests-say.md) explains its five outcomes.

More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Results of tests: who tested what, against what, and the outcome. The conditions for a report are in the Developer Guide. |
| **Token** | `earl10` |
| **Address** | `https://ekgf.org/conformance-profiles/earl10` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [Test results](../terms.md#group-test-results) |
| **Registered family** | [Test results](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Note](../terms.md#note) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [Evaluation and Report Language (EARL) 1.0 Schema](https://www.w3.org/TR/2017/NOTE-EARL10-Schema-20170202/) (2017-02-02) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
