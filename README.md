# Testimony skill

An agent skill for [Testimony](https://github.com/BleonaHalimi/testimony): it teaches a coding agent to add API docs to a Laravel for Rust app, and to keep them complete, stable and free of secrets.

| Skill | What it does |
| --- | --- |
| [`documenting-apis-with-testimony`](skills/documenting-apis-with-testimony/SKILL.md) | Adds Testimony, records the tests, builds the page, sets up `cargo testimony check` in CI, and fixes tests whose responses change between runs |

It's written from trying Testimony on eight real Laravel Rust apps. The problems it covers are the ones those apps hit:

- web-only apps with nothing to record;
- random order numbers and ticket codes;
- IDs in fields not named like IDs;
- missing error-status tests;
- secrets under ordinary names.

## Safe by design

The docs page is meant to be public, so the skill treats everything on it as public:

- no real credentials or personal data in tests;
- the page read and searched for the tests' passwords and keys before anyone else sees it;
- publishing left to you, and nothing sent to any service;
- access tokens kept random rather than made predictable for stable docs;
- the app never opened up to get more on the page: no turned-off authentication, debug routes or accepted fixed tokens.

See [SECURITY.md](SECURITY.md).

## Install

```shell
npx skills add BleonaHalimi/testimony-skill
```

Or, in Claude Code, as a plugin:

```shell
claude plugin marketplace add BleonaHalimi/testimony-skill
claude plugin install documenting-apis-with-testimony@testimony-skill
```

Or from a local copy:

```shell
npx skills add ./testimony-skill
```

The skill goes well with Laravel Rust's own skills, `testing-laravel-rust-apps` in particular, and with [`repeatable-laravel-rust-tests`](https://github.com/BleonaHalimi/laravel-rust-repeatable-tests-skill), which shows how to make random values repeatable in tests.

## Layout

```text
skills/documenting-apis-with-testimony/
├── SKILL.md                       the steps
└── references/check-failures.md   every message `cargo testimony check` prints, and what to do
```

## Licence

MIT. See [LICENSE](LICENSE).
