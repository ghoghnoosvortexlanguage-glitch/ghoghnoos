# Site requirements (the project owner fills in this file)

> Write or paste all site details here (pages, admin section, artificial intelligence, payment, languages,
> integrations, design and anything else). Claude Code takes this file as the reference for building the site.
> The "GhOGhNOOS" section (language introduction, playground, documentation, Qaf) is part of the site too.

## Site goal
(write)

## Pages and sections
(write)

## Users and roles
(write)

## Integrations and external services
(write; if an external service is needed, state that it is through an API and not a dependent library)

## Design and languages
(write: Persian right-to-left, theme and so on)

## Deployment target
(write: personal server, ports, domain; the domain has nothing to do with the choice of language)

## Naming rule (project owner's decision)
The tutorial page and no other page of the site says that GhOGhNOOS took its model from another language or library — no language
says such a thing about itself. The checker `scripts/tutorial-check.sh` tests this rule in `docs/TUTORIAL.md`.

## Comparison page (end of work)
When the language and its libraries are complete, a comparison page with benchmarks is built on the site that compares GhOGhNOOS with
other languages and libraries: run and compile speed, memory use, output size, and the list of capabilities.
Any capability they have and GhOGhNOOS does not is added to the language before publishing the page; the page's numbers must come from actually running
those same benchmarks on this same machine, not from quotes.
