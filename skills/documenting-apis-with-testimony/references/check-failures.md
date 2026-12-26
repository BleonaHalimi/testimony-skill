# What `cargo testimony check` says, and what to do

`check` compares the docs built from the current recordings with `docs/api/testimony.json`. Each line starts with the endpoint and status, such as `GET /api/books/{book} (200):`, and then one of the messages below.

First ask the question that settles most cases: **did the code change?** If the same message appears after recording twice with no code change, the cause is a value that isn't repeatable, not the API.

## Endpoints and examples

| Message | Usually means | Do |
| --- | --- | --- |
| `new endpoint` | A route in the `api` group got its first test. | Rebuild and commit. |
| `no longer in the docs` | The route was removed, or no test calls it any more, or the tests that did now fail early. | If the route still exists, find the test that stopped calling it. |
| `new example` | A test now produces a status code that wasn't recorded before, such as a new `422`. | Rebuild if the status is intended. |
| `this response is no longer recorded` | No test gets that status any more. A test was deleted or changed, or the endpoint stopped returning it. | Check whether the status should still happen. If so, restore a test for it. |

## Fields

The `{part}` is `request` or `response`.

| Message | Usually means | Do |
| --- | --- | --- |
| `the response field `x` was renamed to `y`` | A field is gone and a new one holds the same value. A breaking change for clients. | Make sure it's on purpose, then rebuild. Tell the user it breaks clients. |
| `the response has a new field `x`` | A field was added. Not breaking for most clients. | Rebuild. |
| `the response field `x` is gone` | A field was removed. Breaking. | Same as a rename. |
| `the response in another test has a new field `x`` | A field appeared in a response that isn't the one shown, such as an optional field another test now gets. | Rebuild if intended. |
| `the response field `x`, seen in another test, is gone` | A field went from a response that isn't the one shown. Often a field that's only present in some states, such as `refunded_at`. | Check the test that covered that state still runs, and that the field still exists. |
| `the response field `x` has a different value` | **With no code change:** a value that isn't repeatable. **With a code change:** the value changed. | See "Values that change between runs" below. |
| `the response body changed` | A body that isn't an object changed as a whole, such as a top-level array or string. | Same as a value change. |
| `the request body is sent as a form where it was sent as JSON` | The test now sends the body another way. | Usually a test change. Rebuild if the API really accepts it that way. |

## Requests and headers

| Message | Usually means | Do |
| --- | --- | --- |
| `the request path changed` | The example's path is different, for example another record's slug. | If the slug is random, make it fixed in the test. |
| `the query string changed` | The example's query string is different. | Same as above, for values in the query. |
| `the response has a new header `x`` / `the response header `x` is gone` | Middleware changed, such as CORS or rate limiting. | Rebuild if intended. |
| `the response header `x` has a different value` | A header that changes per run and isn't on Testimony's volatile list. | Freeze or fix the value in tests if you can. If you can't, tell the user. Testimony can't ignore headers yet. |

## The page itself

| Message | Do |
| --- | --- |
| `its summary, description, group or handler changed` | Comes from the OpenAPI document or from the route's handler. Rebuild. |
| `the title is now "…"` / `the base URL is now …` | Only when `--title` or `--base-url` was passed to `check`. Rebuild with the new value, or drop the option. |
| `docs/api/index.html is missing` | Rebuild. Commit `index.html` and `testimony.json` together. |
| A warning that only `index.html` differs, and `check` passes | Testimony was upgraded, or the page was edited by hand. Rebuild and commit. |

## Values that change between runs

Testimony already makes these stable, so they're never the cause:
- numeric IDs in fields named `id`, `…_id` or `…Id`;
- whole UUIDs and ULIDs, anywhere, including inside a longer string;
- ISO 8601 dates;
- Unix timestamps in time-named fields such as `…_at`, `expires` or `exp`;
- headers such as `Date`, `ETag`, `X-Request-Id` and `X-RateLimit-Remaining`.

The usual causes are:

1. **A value made with `laravel::str::random`**, or with a piece of a ULID or UUID, such as an order number `TK-P114C9Q8`. Set it explicitly in the test, or make it through a service the test can swap (see the `repeatable-laravel-rust-tests` skill). If the value guards access, such as a reset token or an admission code, it must stay random: keep it out of the response, or under a name Testimony hides, such as `token`.
2. **A number that is really an ID** but sits in a field with another name, such as `number` or `position`. Database sequences don't reset when a test's transaction rolls back. Rename the field to `…_id` if that's what it is. If it isn't, create the records the test needs inside the test.
3. **A date in another format**, such as `"Dec 25, 2026"` or `"in 3 days"`. Freeze time with `app.freeze_time()` or `app.travel_to(…)`, and make sure the app reads the time with `laravel::now()`.
4. **A value from outside the app**, such as an HTTP call to a real service. Fake it with `client::fake()` or swap the service with `app.swap(…)`.

If the value truly can't be fixed, tell the user. Testimony has no way to ignore a field yet, and rebuilding the docs on every run would hide real changes.
