---
title: The families
nav_order: 3
permalink: /families/
description: One page for each family of graph standards.
---

# The families

Each page has the same parts: the problem, a small example, the versions, the profiles, the tests and the official texts. The examples on all pages tell the same small story, about a bank, and a group of companies that borrows from it. [Start here](../start/README.md) tells it from the beginning. So you can see how each language says it.

| Page | In one sentence |
| --- | --- |
| [RDF and its formats](rdf.md) | Facts in three parts, and the file formats that carry them |
| [RDFS and what follows](rdfs.md) | Simple vocabularies, and new facts that follow from them |
| [OWL 2](owl.md) | Precise vocabularies, in several sizes |
| [SPARQL](sparql.md) | Questions, changes, and the way to send them over the Web |
| [SHACL](shacl.md) | Shapes that data must have |
| [Rules and Datalog](rules.md) | "If this, then that", from simple rules to calculations |
| [Notation3 (N3)](n3.md) | Data and rules in one text |
| [Shared vocabularies](vocabularies.md) | Ready-made words to share with others: terms, datasets, origin, permission, test results, finance |
| [Property graphs](property-graphs.md) | Things and connections, both with details |
| [Two kinds of graphs](two-kinds-of-graphs.md) | RDF and property graphs side by side |
| [Copies of products](products.md) | The behaviour of one version of one program |

## Which pages belong together

![Write facts with RDF. Then say what words mean with RDFS or OWL 2, derive facts with RDFS, OWL 2 or SPARQL RL, and ask questions with SPARQL. Or validate the facts with SHACL, transform them with SPARQL or SPARQL RL, and then ask questions. From written facts you can also go straight to questions.](../diagrams/data-route-wide-light.typ "grapharch:interactive-svg;only-light;wide")
![Write facts with RDF. Then say what words mean with RDFS or OWL 2, derive facts with RDFS, OWL 2 or SPARQL RL, and ask questions with SPARQL. Or validate the facts with SHACL, transform them with SPARQL or SPARQL RL, and then ask questions. From written facts you can also go straight to questions.](../diagrams/data-route-wide-dark.typ "grapharch:interactive-svg;only-dark;wide")
![Write facts with RDF. Then say what words mean with RDFS or OWL 2, derive facts with RDFS, OWL 2 or SPARQL RL, and ask questions with SPARQL. Or validate the facts with SHACL, transform them with SPARQL or SPARQL RL, and then ask questions. From written facts you can also go straight to questions.](../diagrams/data-route-narrow-light.typ "grapharch:interactive-svg;only-light;narrow")
![Write facts with RDF. Then say what words mean with RDFS or OWL 2, derive facts with RDFS, OWL 2 or SPARQL RL, and ask questions with SPARQL. Or validate the facts with SHACL, transform them with SPARQL or SPARQL RL, and then ask questions. From written facts you can also go straight to questions.](../diagrams/data-route-narrow-dark.typ "grapharch:interactive-svg;only-dark;narrow")

This is the way that data often goes in the RDF world. No standard asks for this order, and you can leave out steps.

- **Validate** means: compare the facts with a description of what they must look like. SHACL gives a report of what is wrong.
- **Derive** means: add facts that follow from the ones you have.
- **Transform** means: make other facts from them, for example in the words that another program expects. A `CONSTRUCT` query of [SPARQL](sparql.md) does that, and so can rules.

**SPARQL RL** is short for [SPARQL 1.2 RL](rules.md#sparql-12-rl), the new language for rules from W3C. It is still a draft. There are [other rule languages](rules.md) too, such as the older [Notation3](n3.md).
