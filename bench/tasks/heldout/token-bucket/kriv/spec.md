# Token bucket

Implement this type and function:

```kriv
type Bucket = { tokens: Int, last_refill_ms: Int }

fn take_token(bucket: Bucket, capacity: Int, refill_per_tick: Int, tick_ms: Int) -> Bool needs { time }
```

Rules:
- `capacity`, `refill_per_tick`, and `tick_ms` are positive integers. Any other value (zero or negative) fails with `"invalid bucket"` before changing the bucket.
- `bucket.tokens` is the current token count and `bucket.last_refill_ms` is the time of the last refill. The caller sets the starting values; the function does not reset them.
- Read `now = time.now_ms()`. Callers use non-decreasing times.
- Refill first: if `now - bucket.last_refill_ms >= tick_ms`, compute `ticks = (now - bucket.last_refill_ms) / tick_ms`, set `bucket.tokens = min(capacity, bucket.tokens + ticks * refill_per_tick)`, and set `bucket.last_refill_ms = bucket.last_refill_ms + ticks * tick_ms`. Leftover time stays in `last_refill_ms`.
- Then, if `bucket.tokens > 0`, subtract 1 from `bucket.tokens` and return `true`. Otherwise return `false` and do not change the bucket.
- Read time only through `time.now_ms()`.
- `bucket` is a shared mutable struct: changes are visible to the caller.

Example with `capacity = 2`, `refill_per_tick = 1`, `tick_ms = 1000`, and `bucket = { tokens: 2, last_refill_ms: 0 }`:
- At `0`: allowed. `tokens = 1`, `last_refill_ms = 0`.
- At `500`: allowed. `tokens = 0`, `last_refill_ms = 0`.
- At `600`: rejected. `tokens = 0`, `last_refill_ms = 0`.
- At `1500`: one tick refills 1 token (`last_refill_ms = 1000`); allowed. `tokens = 0`.
- At `1999`: rejected. `tokens = 0`, `last_refill_ms = 1000`.
- At `2000`: one tick refills 1 token (`last_refill_ms = 2000`); allowed. `tokens = 0`.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: `take_token` declares `needs { time }` and reads `time.now_ms()`. Tests set the time with `fake.clock(ms)` and call `take_token` without a clock argument.
- Kriv `Int` has no non-integer values; the non-integer parameter cases in the TypeScript test are omitted. Integer division truncates toward zero, which is floor division for the non-negative elapsed times used here.
- The field `lastRefillMs` is named `last_refill_ms`.
