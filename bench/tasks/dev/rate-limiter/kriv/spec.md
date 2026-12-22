# Sliding-window rate limiter

Implement these functions and types:

```kriv
type Limiter = { hits: [Int] }

fn allow_request(limiter: Limiter, limit: Int, window_ms: Int) -> Bool needs { time }
```

Rules:
- `limit` and `window_ms` are positive integers.
- `time.now_ms()` gives the current time in milliseconds. Callers use non-decreasing times.
- A request at time `now` is allowed when the number of stored timestamps `t` in `limiter.hits` with `t > now - window_ms` and `t <= now` is less than `limit`. A hit exactly at `now - window_ms` is expired.
- When allowed: append `now` to `limiter.hits` and return `true`.
- When rejected: do not change `limiter.hits` and return `false`.
- Read time only through `time.now_ms()`.
- `limiter.hits` is a shared mutable list: appending a hit changes the caller's `Limiter`.

Example with `limit = 2`, `window_ms = 1000`:
- At `0`: allowed. `hits = [0]`.
- At `100`: allowed. `hits = [0, 100]`.
- At `999`: rejected (0 and 100 are inside `(-1, 999]`). `hits = [0, 100]`.
- At `1000`: allowed (0 is at the boundary and expired; only 100 is inside `(0, 1000]`). `hits = [0, 100, 1000]`.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: `allow_request` declares `needs { time }` and reads `time.now_ms()`.
