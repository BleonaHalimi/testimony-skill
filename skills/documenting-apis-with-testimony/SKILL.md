---
name: documenting-apis-with-testimony
description: Adds Testimony to a Laravel for Rust app and keeps its API docs page complete, stable and free of secrets. Covers recording the tests, building the page, running `cargo testimony check` in CI, and fixing tests whose responses change between runs. Use it whenever someone wants API docs or an API reference for a Laravel Rust app, mentions Testimony, `laravel-testimony` or `cargo testimony`, asks to document endpoints from tests, or has a docs check failing in CI, even if they don't name Testimony.
---

# Documenting APIs with Testimony

Testimony records the requests and responses an app's own tests make, and builds one self-contained docs page from them. The page is only as good as the tests. An endpoint no test calls has no example, a status no test triggers isn't shown, and a value a test makes up at random changes the docs on every run. Most of this work is therefore in the tests, not in Testimony.

Read the app's `README` for Testimony, or `docs/how-it-works.md` in the Testimony repository, when you need a detail this skill doesn't give. Don't guess Testimony's behaviour from other doc generators.

## 1. Check the app can be documented

1. **Versions.** `laravel-rust` 0.4 or 0.5 in `Cargo.toml`, and Rust 1.99 or later.
2. **An API to record.** Only requests to routes in the `api` group are recorded: the routes in `src/routes/api.rs`, which answer under `/api`. Run `laravel route:list` (or `cargo run -- route:list`) to see them. Of those, only JSON responses and empty ones such as `204` are recorded.
3. **If the app has only web routes** (Inertia pages, form posts in `src/routes/web.rs`), Testimony has nothing to record. Say so and stop: don't move routes into the `api` group to get docs.

## 2. Add it

```shell
cargo add laravel-testimony
cargo install cargo-testimony --locked
```

Register the provider in `src/app.rs`, on the existing `Application::configure()` chain. Add it to the app's existing `with_providers` call if there is one, rather than adding a second call:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_testimony::TestimonyServiceProvider);
    })
```

It does nothing unless `TESTIMONY_RECORD` is set, so it's safe in production.

## 3. Record and build

```shell
rm -rf target/testimony
TESTIMONY_RECORD=1 cargo test
cargo testimony build --title "Shop API" --base-url https://shop.test
```

- In PowerShell: `Remove-Item -Recurse -Force target/testimony -ErrorAction SilentlyContinue; $env:TESTIMONY_RECORD=1; cargo test`.
- **Always delete `target/testimony` first.** Recordings add up between runs, and an old one can hide a change.
- In a Cargo workspace, the tests run in the package's own directory, so recordings land in `<package>/target/testimony`. Pass that folder with `--recordings`.
- The page is `docs/api/index.html`, next to `docs/api/testimony.json`. Commit both. The title and base URL are remembered, so later builds need no options.
- If another crate exports an OpenAPI 3 JSON document, pass `--openapi openapi.json` to both `build` and `check`. Endpoints no test calls then show as "No example yet". Only JSON is read: convert YAML first.

**Nothing recorded?** Check these in order:
1. `TESTIMONY_RECORD` really was set, which is the usual problem in PowerShell.
2. The provider is registered.
3. The tests call `/api/...` routes and get JSON back.
4. You're looking in the right folder, which matters in a workspace.

`cargo testimony build` names the folder it looked in.

## 4. Read the page before anyone else does

The page is meant to be published, so treat everything in it as public. Publishing it, to GitHub Pages or anywhere else, is the user's decision. Show them the page and what you checked. Don't publish it yourself, and don't upload the page or the recordings to any other service.

Open `docs/api/index.html` and look at every example. Testimony hides values by name and by well-known formats, so a value that is neither reaches the page:

- **Secret names** are hidden, such as `password`, `token`, `secret`, `api_key`, `otp`, `pin`, `cvc` and any name containing `token` or `password`. So is the `Authorization` header, along with credentials, tokens and keys in URLs, JSON Web Tokens, Sanctum tokens, and keys such as `sk_live_…` and `ghp_…`.
- **A token in a URL's path is not hidden.** Only a URL's query and fragment are, so `https://shop.test/reset/<token>`, under a name like `reset_link`, reaches the page whole. A response shouldn't carry a live reset or invitation token at all. If one must, ask the user to put it under a hidden name such as `reset_token`, or in the query.
- **Plain `code` is not hidden**, because error and country codes use it too. If the API sends a one-time code as `code`, tell the user. Renaming it to `otp` or `verification_code` changes the API, so it's their call.
- **Test fixtures are published.** Real-looking emails, phone numbers or addresses copied from production data end up on the page. Use `example.com` addresses and obviously fictional people.
- **Tests never hold real credentials.** Use made-up passwords and keys, such as `correct-horse-battery`, and fake outside services (`client::fake()`, `app.swap(…)`), so a real key can't be recorded even if hiding missed it.
- **Search before you hand it over.** Search `docs/api` for every password and key the tests use. Each should appear only as `[hidden]`, if at all. Do the same with the test fixtures' names and emails, if any of them could belong to a real person.

## 5. Write tests that make good docs

Every test that calls an `api` route is an example. Write them for a reader as well as for correctness.

- **Cover each status the API can return.** The page shows one example per endpoint and status, so a `401`, `403`, `404` or `422` with no test isn't documented. For each endpoint, test:
  - the unauthenticated request;
  - a forbidden or other-tenant request;
  - invalid input, with the field that fails;
  - the success.
- **Send JSON the way clients do:** `.json(json!({ … }))`, `.token("…")` for Bearer auth. The code samples on the page copy what the test sent.
- **Use values a reader understands.** `"name": "Ada Lovelace"` reads better than `"name": "test"`. Faker values are fine: `#[laravel::test]` seeds Faker from the test's name, so they're the same on every run. Renaming a test changes its Faker values, though, and may change the example shown.
- **Name ID fields `id` or `…_id`.** Numeric IDs are made stable by their field name only. An auto-increment number in a field called `number` or `parent` changes with the order the tests run in.
- **Keep values your app makes at random out of responses**, or fix them in tests:
  - `laravel::str::random` output;
  - a slice of a ULID such as `TKT-QXWKWHCBSK`;
  - a random suffix on a slug.

  Whole UUIDs and ULIDs are made stable, even inside a longer string. Pieces of them aren't. Testimony has no setting to ignore a field, so the value itself has to become repeatable. Set it from the test, or make it through a service the test swaps. The app keeps the random version, and the predictable one lives only in the tests:

  ```rust
  // src/services/codes.rs: the app's only implementation
  pub trait Codes: Send + Sync { fn next(&self, prefix: &str) -> String; }
  pub struct RandomCodes;
  impl Codes for RandomCodes {
      fn next(&self, prefix: &str) -> String { format!("{prefix}-{}", laravel::str::random(8).to_uppercase()) }
  }
  #[laravel::container::singleton(as = dyn Codes)]
  async fn random_codes() -> laravel::Result<RandomCodes> { Ok(RandomCodes) }

  // In a handler: `codes: Inject<dyn Codes>`. Elsewhere: `laravel::resolve::<dyn Codes>().await?`.
  // In a test, with a `SequentialCodes` defined in tests/:
  app.swap_as(std::sync::Arc::new(SequentialCodes::default()) as std::sync::Arc<dyn Codes>);
  ```

  The `repeatable-laravel-rust-tests` skill explains this pattern in full. **A token that guards access never becomes predictable** for the sake of stable docs: reset tokens, API tokens, one-time codes, invitation links and admission codes stay random in the app. Keep them out of the response, or under a name Testimony hides.
- **Freeze time for dates that aren't ISO 8601.** ISO dates and Unix timestamps in time-named fields are made stable. "3 minutes ago" or "25 Dec 2026" aren't. Use `app.freeze_time()` or `app.travel_to(…)`, and read the time in the app with `laravel::now()`.

Then check the docs are stable before you commit them. Record from scratch a second time and run `cargo testimony check`. With no code change, it must pass. If it doesn't, the difference it names is a value that changes between runs: fix the test, as above.

## 6. Keep the docs honest in CI

Add these steps after the app's normal test job:

```yaml
- run: cargo install cargo-testimony --version 0.1.0 --locked
- run: rm -rf target/testimony
- run: cargo test
  env:
    TESTIMONY_RECORD: "1"
- run: cargo testimony check
```

- Pin the version. After upgrading `cargo-testimony`, run `cargo testimony build` and commit `docs/api`. Until then `check` warns that `index.html` differs, but passes.
- Don't let a cache of `target/` keep old recordings: the `rm -rf` step must stay.
- Pass the same `--openapi`, `--recordings` and `--out` options to `check` as to `build`.

## 7. When `check` fails

`check` prints one line per difference, such as:

```text
- GET /api/books/{book} (200): the response field `title` was renamed to `name`
```

Decide whether the API changed on purpose:

- **On purpose:** run `cargo testimony build` and commit `docs/api` with the code change. Mention breaking changes, such as a removed or renamed field, to the user.
- **Not on purpose:** it's a regression, so fix the code, not the docs.
- **Neither:** nothing in the API changed, but a value did. That's a test that isn't repeatable: fix it as in section 5, never by rebuilding the docs on every run.

[references/check-failures.md](references/check-failures.md) lists every message `check` prints, what usually causes it, and what to do.

## Don't

- Don't edit `docs/api/index.html` or `testimony.json` by hand: rebuild them.
- Don't commit `target/testimony`. Recordings keep the real IDs, dates and test data. Secrets are hidden in them, but only the ones Testimony recognises.
- Don't add tests only to fill the page. Every example should be a case the API really handles.
- Don't work around the hiding. Don't rename a secret field to an ordinary name, decode or log hidden values, or patch Testimony's rules to show more.
- Don't open anything up to get more on the page. That rules out turning off authentication for recording, adding debug or test-only routes, making the recorder or the app accept a fixed token, or moving private routes into the `api` group. The page documents the API as it really behaves, including its `401`s.
- Don't send recordings or the page to any service, and don't add code that does. Testimony itself only writes local files.
- Don't document routes the app means to keep private, such as admin or internal endpoints, without asking. A docs page tells anyone who reads it what to try.
