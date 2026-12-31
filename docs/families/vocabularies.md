---
title: Shared vocabularies
parent: The families
nav_order: 8
permalink: /families/vocabularies/
description: "SKOS, Dublin Core, DCAT, DPROD, PROV, ODRL, PROF, EARL and FIBO: ready-made words for RDF data, and what it means to conform to them."
---

# Shared vocabularies

RDF says how to write facts, but not which words to use. For your own subject you make those words yourself. For subjects that everyone has, such as *title*, *dataset* or *permission*, others have made them already. And some industries have done it together for their own subjects.

## The problem

Three banks each publish figures about their loans. One writes `ex:maker`, the second `ex:producedBy`, and the third `ex:author`. All three mean the same, and no program knows it. If all three use `dct:creator`, a program for one works for the others too.

## Which one is for what?

![Vocabularies for RDF data, in five groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. Finance: FIBO, as standards of OMG and as a new version each quarter. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The quarterly FIBO is from its community. The others are standards.](../diagrams/vocabularies-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Vocabularies for RDF data, in five groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. Finance: FIBO, as standards of OMG and as a new version each quarter. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The quarterly FIBO is from its community. The others are standards.](../diagrams/vocabularies-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Vocabularies for RDF data, in five groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. Finance: FIBO, as standards of OMG and as a new version each quarter. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The quarterly FIBO is from its community. The others are standards.](../diagrams/vocabularies-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Vocabularies for RDF data, in five groups. Words and descriptions: SKOS for lists of terms and DCMI Metadata Terms for title, creator and date. Data to find and use: DCAT for catalogues and DPROD for data products. Origin and permission: PROV for where it came from and ODRL for what you may do. Standards and tests: PROF for profiles of standards and EARL for test results. Finance: FIBO, as standards of OMG and as a new version each quarter. DPROD is a draft. PROF and EARL are Notes of W3C and not standards. The quarterly FIBO is from its community. The others are standards.](../diagrams/vocabularies-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

You don't choose one of them. They are made to be used together.

## An example

The bank makes a list of what it lent to each group of companies. It offers that list as a **data product**: data with an owner and a purpose, made for others to use. The owner is Ada, who works in the risk department.

```turtle
ex:group-loans a dprod:DataProduct ;                      # DPROD
    rdfs:label "Loans per group" ;
    dprod:purpose "See how much we lent to each group of companies." ;
    dprod:dataProductOwner ex:ada ;
    dprod:outputDataset ex:group-loans-2026 .

ex:group-loans-2026 a dcat:Dataset ;                      # DCAT
    dct:title "Loans per group, 2026"@en ;          # DCMI Metadata Terms
    dcat:theme ex:mortgage-loan ;
    prov:wasDerivedFrom ex:loan-system ;            # PROV
    odrl:hasPolicy ex:for-the-supervisor .          # ODRL

ex:ada a prov:Agent .

ex:mortgage-loan a skos:Concept ;                   # SKOS
    skos:prefLabel "mortgage loan"@en , "hypothecaire lening"@nl .

ex:for-the-supervisor a odrl:Set ;
    odrl:permission [
        odrl:target ex:group-loans-2026 ;
        odrl:action odrl:use ] .
```

A program that has never heard of this bank can now find the dataset, show it in two languages, say where it came from, and tell the supervisor that it may be used.

## FIBO, the words of finance

**FIBO**, the Financial Industry Business Ontology, has definitions for companies, ownership, control, loans, securities and much more. It is larger than the other vocabularies here, and it goes further: it is an **ontology**, with [machine-readable meaning](two-kinds-of-graphs.md#meaning-that-a-program-can-use) in [OWL](owl.md).

The story of [Start here](../start/README.md) uses words that we made up. This is what FIBO has for them:

| Our word | In FIBO | What FIBO says it is |
| --- | --- | --- |
| Company | *legal entity*. FIBO takes it from [Commons](https://www.omg.org/spec/Commons/), a set of general ontologies of OMG | A company or other organization that can make contracts, take on debts and repay them, under the law of some country |
| Controls | [*is controlling affiliate of*](https://spec.edmcouncil.org/fibo/ontology/BE/OwnershipAndControl/CorporateControl/isControllingAffiliateOf) | "controls directly, or indirectly through one or more intermediaries" |
| Loan | [*loan*](https://spec.edmcouncil.org/fibo/ontology/LOAN/LoansGeneral/Loans/Loan) | A debt instrument: one party extends money or credit to another, which will repay it as the contract says |
| Business loan | [*commercial loan*](https://spec.edmcouncil.org/fibo/ontology/LOAN/LoansSpecific/CommercialLoans/CommercialLoan) | A loan to a company or another organization, and not to a consumer |
| Mortgage | [*loan secured by real estate*](https://spec.edmcouncil.org/fibo/ontology/LOAN/RealEstateLoans/Mortgages/LoanSecuredByRealEstate) | A loan for which a right to land or a building is essential: without it, the bank would not have lent the money on these terms |
| Borrower | [*borrower*](https://spec.edmcouncil.org/fibo/ontology/FBC/DebtAndEquities/Debt/Borrower) | The party that has to repay the amount, with interest and fees |
| Security | [*collateral*](https://spec.edmcouncil.org/fibo/ontology/FBC/DebtAndEquities/Debt/Collateral) | Something pledged to make sure that an obligation is met |

Look at *mortgage*. In daily speech it is the loan. In FIBO a mortgage is the agreement that gives the bank a right to the building, and the loan is something else. FIBO says why: if you call both a mortgage, you mix up several things that a bank has to keep apart. That is the value of such an ontology. People from many banks have already had these discussions.

It is also why you can't just replace your words by those of FIBO. Somebody who knows the business has to compare the definitions.

### Which FIBO?

There are two forms, and people call both "FIBO":

- **The parts at OMG** are formal specifications: Foundations, Business Entities, Financial Business and Commerce, and Indices and Indicators. They don't change, but they are from 2017 and 2018, and there is none for loans.
- **The version of each quarter**, from the EDM Council, has everything, also loans, and it changes.

So a good claim says which one, and which of its concepts.

## What does it mean to conform?

"Supports SKOS" says even less than "supports SPARQL". A vocabulary is only a set of words, so ask two things. *Who* conforms: the data, or a product that makes, reads or checks such data? And what does the text demand?

| Profile | What its text says about conforming | Can a program check it? |
| --- | --- | --- |
| [`skos`](../profiles/vocabularies/skos.md) | It has no formal idea of conformance. But it says when data contradicts SKOS. For example, a term has at most one preferred name in each language | Yes, for contradictions |
| [`dcmi-terms-2020`](../profiles/vocabularies/dcmi-terms-2020.md) | Nothing. It only says what each word means | Hardly |
| [`dcat3`](../profiles/vocabularies/dcat3.md), [`dcat2`](../profiles/vocabularies/dcat2.md) | Four conditions for a catalogue. One is that it uses the words as they are defined | Partly |
| [`dprod10`](../profiles/vocabularies/dprod10.md) | A data product conforms if it satisfies the SHACL shapes of the specification. They check the kind of each value, and don't make any field required | **Yes, completely** |
| [`prov-o`](../profiles/vocabularies/prov-o.md) | Which parts of the text count, but no list of conditions for data | Partly |
| [`prov-constraints`](../profiles/vocabularies/prov-constraints.md) | Exactly when a description of an origin is valid, and what a program that checks it must do | **Yes, with 238 official tests** |
| [`odrl22`](../profiles/vocabularies/odrl22.md), [`odrl22-core`](../profiles/vocabularies/odrl22-core.md) | Rules for a policy, and for programs that read one | Partly |
| [`prof`](../profiles/vocabularies/prof.md) | Which parts of the text count. It announces SHACL shapes as tests, but the text has an open issue about them | Partly |
| [`earl10`](../profiles/vocabularies/earl10.md) | A list of conditions for a report, in the [Developer Guide](https://www.w3.org/TR/2017/NOTE-EARL10-Guide-20170202/). For example, each result has exactly one test and one thing that was tested | Yes, for these conditions |
| [`fibo-fnd12`](../profiles/vocabularies/fibo-fnd12.md), [`fibo-be11`](../profiles/vocabularies/fibo-be11.md), [`fibo-fbc10`](../profiles/vocabularies/fibo-fbc10.md), [`fibo-ind10`](../profiles/vocabularies/fibo-ind10.md) | At least one concept of your system matches one of FIBO, and your system allows no data that contradicts it | Partly. A reasoner finds contradictions in the data, but people have to say what matches |
| [`fibo-2026q3`](../profiles/vocabularies/fibo-2026q3.md) | Nothing of its own. Read it like the parts at OMG | Partly, in the same way |

> [!TIP]
> Data that only uses the right words can still be nonsense. A good claim names the profile, says what was checked and how: *"Our catalogue conforms to* [`dcat3`](../profiles/vocabularies/dcat3.md)*. We checked it with these SHACL shapes, on this day."*

## Your own rules on top

DCAT has almost no fields that you *must* fill in, because it has to work for everyone. So groups of organizations add their own rules: *in our catalogues every dataset has a contact*. DCAT calls that a **DCAT profile**, and its rules say that a catalogue that follows the profile also conforms to DCAT. [DCAT-AP](https://semiceu.github.io/DCAT-AP/releases/3.0.0/), for open data in Europe, is a well-known one. ODRL has profiles too.

**PROF** is the vocabulary to describe such profiles. The [list of this site](../profiles/README.md) is written with it. **EARL** is for the results: with both, you can say in data *which* profile was tested, and *what* came out. [What a test suite says](../guide/what-tests-say.md) shows its five outcomes.

## The official texts

- [SKOS Reference](https://www.w3.org/TR/2009/REC-skos-reference-20090818/), 18 August 2009, a standard of W3C
- [DCMI Metadata Terms](https://www.dublincore.org/specifications/dublin-core/dcmi-terms/2020-01-20/), 20 January 2020
- [DCAT 3](https://www.w3.org/TR/2024/REC-vocab-dcat-3-20240822/), 22 August 2024, and [DCAT 2](https://www.w3.org/TR/2020/REC-vocab-dcat-2-20200204/), 4 February 2020
- [DPROD 1.0 beta 2](https://www.omg.org/spec/DPROD/1.0/Beta2/), September 2026, and [a guide](https://ekgf.org/dprod/). It is adopted by OMG but not final. EKGF, which also makes this site, works on it
- [PROV-O](https://www.w3.org/TR/2013/REC-prov-o-20130430/) and [PROV-CONSTRAINTS](https://www.w3.org/TR/2013/REC-prov-constraints-20130430/), 30 April 2013
- [ODRL Information Model](https://www.w3.org/TR/2018/REC-odrl-model-20180215/) and [Vocabulary](https://www.w3.org/TR/2018/REC-odrl-vocab-20180215/), 15 February 2018
- [PROF](https://www.w3.org/TR/2019/NOTE-dx-prof-20191218/), 18 December 2019, and [EARL](https://www.w3.org/TR/2017/NOTE-EARL10-Schema-20170202/), 2 February 2017. Both are Notes, not standards
- FIBO at OMG: [Foundations 1.2](https://www.omg.org/spec/EDMC-FIBO/FND/1.2/), December 2017, [Business Entities 1.1](https://www.omg.org/spec/EDMC-FIBO/BE/1.1/), January 2018, [Financial Business and Commerce 1.0](https://www.omg.org/spec/EDMC-FIBO/FBC/1.0/) and [Indices and Indicators 1.0](https://www.omg.org/spec/EDMC-FIBO/IND/1.0/), both July 2017
- [FIBO of the EDM Council](https://spec.edmcouncil.org/fibo/), with [the version of the third quarter of 2026](https://github.com/edmcouncil/fibo/releases/tag/master_2026Q3), 20 October 2026

Next: [property graphs](property-graphs.md).
