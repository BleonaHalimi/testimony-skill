# Security

## What this skill does

`documenting-apis-with-testimony` is instructions only: it has no scripts. It tells a coding agent to:

- hide secrets: never put real credentials or personal data in tests, read the page before anyone else does, and search it for every password and key the tests use;
- leave publishing the docs page to the user, and never send recordings or the page to any service;
- keep tokens that guard access random, never predictable for the sake of stable docs;
- never open the app up to get more on the page: no turned-off authentication, debug or test-only routes, accepted fixed tokens, or private routes moved into the `api` group.

## Reporting a problem

If the skill could lead an agent to leak a secret, weaken an app, or do anything harmful, please report it privately through GitHub's **Report a vulnerability** button on this repository's Security tab, rather than in a public issue.
