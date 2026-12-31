---
title: "ODRL 2.2"
nav_order: 10
permalink: /odrl22/
grapharch:
  subject: "https://ekgf.org/conformance-profiles/odrl22"
---

<!-- Made from profiles.ttl by scripts/generate.py. Do not change this file. -->

# ODRL 2.2

ODRL, the Open Digital Rights Language, says what may be done with something.

```turtle
ex:for-the-supervisor a odrl:Set ;
    odrl:permission [
        odrl:target ex:group-loans-2026 ;
        odrl:action odrl:distribute ] .
```

This profile has the core words, as in [`odrl22-core`](odrl22-core.md), and also the **common words**: kinds of actions such as *print* or *distribute*, and limits such as a date or a number of times. W3C lists the common words as ready to use, but that part of the text is not binding.

Three kinds of products can support it, so a claim should say which:

- it **writes** policies
- it **validates** them: is this a correct policy?
- it **evaluates** them: is this action allowed now?

A sector can add words of its own in an *ODRL profile*. If a program doesn't know the profile that a policy names, it must stop, says the text. ODRL describes what is allowed. It doesn't stop anybody from doing something else.

More on the page [Shared vocabularies](../../families/vocabularies.md).

## Facts

| Fact | Value |
| --- | --- |
| **In short** | Policies with the core words of ODRL and also its common words, such as kinds of actions and limits in time. |
| **Token** | `odrl22` |
| **Address** | `https://ekgf.org/conformance-profiles/odrl22` |
| **Family** | [Shared vocabularies](../../families/vocabularies.md) |
| **Group** | [Policies](../terms.md#group-policies) |
| **Registered family** | [Policies](https://github.com/EKGF/ekg-ontologies/blob/main/dataset/well-known-families.ttl) |
| **Status** | [Recommendation](../terms.md#recommendation) |
| **Token is** | [draft](../terms.md#draft) |
| **Specification** | [ODRL Vocabulary & Expression 2.2](https://www.w3.org/TR/2018/REC-odrl-vocab-20180215/) (2018-02-15) |
| **Publisher** | [W3C](../terms.md#publisher-w3c) |
| **Access** | [free](../terms.md#free) |
| **Has the profiles** | [ODRL 2.2 Core](../vocabularies/odrl22-core.md) |

The same facts for programs: [profiles.ttl](https://ekgf.org/conformance-profiles/list/profiles.ttl) (Turtle).
