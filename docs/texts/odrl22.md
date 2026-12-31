ODRL, the Open Digital Rights Language, says what may be done with something.

```turtle
ex:for-the-supervisor a odrl:Set ;
    odrl:permission [
        odrl:target ex:group-loans-2026 ;
        odrl:action odrl:distribute ] .
```

This profile has the core words, as in [`odrl22-core`](../profiles/vocabularies/odrl22-core.md), and also the **common words**: kinds of actions such as *print* or *distribute*, and limits such as a date or a number of times. W3C lists the common words as ready to use, but that part of the text is not binding.

Three kinds of products can support it, so a claim should say which:

- it **writes** policies
- it **validates** them: is this a correct policy?
- it **evaluates** them: is this action allowed now?

A sector can add words of its own in an *ODRL profile*. If a program doesn't know the profile that a policy names, it must stop, says the text. ODRL describes what is allowed. It doesn't stop anybody from doing something else.

More on the page [Shared vocabularies](../families/vocabularies.md).
