# Sliding-window rate limiter

Implement these functions and types:

```ts
export interface Clock {
  nowMs(): number;
}
export interface Limiter {
  hits: number[];
}
export function allowRequest(
  limiter: Limiter,
  clock: Clock,
  limit: number,
  windowMs: number,
): boolean;
```

Rules:
- `limit` and `windowMs` are positive integers.
- `clock.nowMs()` gives the current time in milliseconds. Callers use non-decreasing times.
- A request at time `now` is allowed when the number of stored timestamps `t` in `limiter.hits` with `t > now - windowMs` and `t <= now` is less than `limit`. A hit exactly at `now - windowMs` is expired.
- When allowed: append `now` to `limiter.hits` and return `true`.
- When rejected: do not change `limiter.hits` and return `false`.
- Read time only from the `Clock` argument.

Example with `limit = 2`, `windowMs = 1000`:
- At `0`: allowed. `hits = [0]`.
- At `100`: allowed. `hits = [0, 100]`.
- At `999`: rejected (0 and 100 are inside `(-1, 999]`). `hits = [0, 100]`.
- At `1000`: allowed (0 is at the boundary and expired; only 100 is inside `(0, 1000]`). `hits = [0, 100, 1000]`.
