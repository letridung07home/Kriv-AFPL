# Retry with backoff

Implement these functions and types:

```ts
export interface AttemptService {
  attempt(n: number): Promise<string>;
}
export interface Clock {
  sleep(ms: number): Promise<void>;
}
export async function fetchWithRetry(
  service: AttemptService,
  clock: Clock,
  maxAttempts: number,
): Promise<string>;
```

Rules:
- Call `service.attempt(n)` with `n = 1, 2, ...` up to `maxAttempts` times. No other numbers.
- An attempt succeeds when its promise resolves with a non-empty string. Return that string.
- An attempt fails when its promise rejects, or when it resolves with `""`.
- After a failed attempt, if attempts remain, wait with `clock.sleep(delay)`. The wait after attempt `k` fails is `100 * 2^(k-1)` milliseconds: 100 after attempt 1, 200 after attempt 2, 400 after attempt 3, and so on.
- Do not sleep after the final attempt.
- If all `maxAttempts` attempts fail, throw `new Error("attempts exhausted")`.
- If `maxAttempts < 1`, throw `new Error("invalid maxAttempts")` without calling `service.attempt` or `clock.sleep`.
- Wait only with `clock.sleep`; do not use real timers.

Examples:
- Attempt 1 fails and attempt 2 returns `"ok"` with `maxAttempts = 3`: sleeps are `[100]`, result is `"ok"`.
- Three failed attempts with `maxAttempts = 3`: sleeps are `[100, 200]`, then throws `Error("attempts exhausted")`.
- `maxAttempts = 1` and the attempt fails: no sleep, throws `Error("attempts exhausted")`.
