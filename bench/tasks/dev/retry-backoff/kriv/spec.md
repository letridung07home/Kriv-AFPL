# Retry with backoff

Implement `fn fetch_with_retry(url: String, max_attempts: Int) -> String needs { http, time }`.

Rules:
- Each attempt sends exactly one HTTP request: `HttpRequest { method: "GET", url: url, headers: { "accept": "text/plain" }, body: null }`.
- An attempt succeeds when the response status is `200` and its body is a non-empty string. Return that body.
- An attempt fails when the response status is not `200`, or the status is `200` with an empty body.
- Call the attempts in order `1, 2, ...`, at most `max_attempts` times. Send no other requests.
- After a failed attempt `k`, if attempts remain, wait with `time.sleep(delay)`. The wait after attempt `k` fails is `100 * 2^(k-1)` milliseconds: 100 after attempt 1, 200 after attempt 2, 400 after attempt 3, and so on.
- Do not sleep after the final attempt.
- If all `max_attempts` attempts fail, fail with `"attempts exhausted"`.
- If `max_attempts < 1`, fail with `"invalid maxAttempts"` before any request or sleep.
- Wait only with `time.sleep`; do not use real timers.

Examples:
- Attempt 1 fails (status 500) and attempt 2 returns status 200 with body `"ok"`, `max_attempts = 3`: sleeps are `[100]`, result is `"ok"`.
- Three failed attempts with `max_attempts = 3`: sleeps are `[100, 200]`, then fails with `"attempts exhausted"`.
- `max_attempts = 1` and the attempt fails: no sleep, fails with `"attempts exhausted"`.

## Kriv translation notes

- The TypeScript baseline passes an `AttemptService` interface that returns a promise for a string, and a `Clock` interface with `sleep`. Kriv v0 has no interfaces, first-class functions or async. This task is rewritten as an HTTP retry: each attempt is a `GET` request to `url` through the `http` capability, a `200` response with a non-empty body is a success, and any other status or an empty body is a failure. Wait durations use `time.sleep`. This is the deliberate interface-parameter translation recorded in `docs/m1-decisions.md` section 7; the retry loop, attempt count, backoff values, exhaustion and invalid-limit behaviour keep the same meaning.
- Tests queue fake responses with `fake.http("GET", url, status, body)`, read the sent requests with `fake.requests()`, and read the waits with `fake.sleeps()`.
