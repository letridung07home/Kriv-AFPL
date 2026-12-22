# Token bucket

Implement these functions and types:

```ts
export interface Clock {
  nowMs(): number;
}
export interface Bucket {
  tokens: number;
  lastRefillMs: number;
}
export function takeToken(
  bucket: Bucket,
  clock: Clock,
  capacity: number,
  refillPerTick: number,
  tickMs: number,
): boolean;
```

Rules:
- `capacity`, `refillPerTick`, and `tickMs` are positive integers. Any other value (zero, negative, or non-integer) throws `new Error("invalid bucket")` before changing the bucket.
- `bucket.tokens` is the current token count and `bucket.lastRefillMs` is the time of the last refill. The caller sets the starting values; the function does not reset them.
- Read `now = clock.nowMs()`. Callers use non-decreasing times.
- Refill first: if `now - bucket.lastRefillMs >= tickMs`, compute `ticks = Math.floor((now - bucket.lastRefillMs) / tickMs)`, set `bucket.tokens = Math.min(capacity, bucket.tokens + ticks * refillPerTick)`, and set `bucket.lastRefillMs = bucket.lastRefillMs + ticks * tickMs`. Leftover time stays in `lastRefillMs`.
- Then, if `bucket.tokens > 0`, subtract 1 from `bucket.tokens` and return `true`. Otherwise return `false` and do not change the bucket.
- Read time only from the `Clock` argument.

Example with `capacity = 2`, `refillPerTick = 1`, `tickMs = 1000`, and `bucket = { tokens: 2, lastRefillMs: 0 }`:
- At `0`: allowed. `tokens = 1`, `lastRefillMs = 0`.
- At `500`: allowed. `tokens = 0`, `lastRefillMs = 0`.
- At `600`: rejected. `tokens = 0`, `lastRefillMs = 0`.
- At `1500`: one tick refills 1 token (`lastRefillMs = 1000`); allowed. `tokens = 0`.
- At `1999`: rejected. `tokens = 0`, `lastRefillMs = 1000`.
- At `2000`: one tick refills 1 token (`lastRefillMs = 2000`); allowed. `tokens = 0`.
