# Next cron times

Implement `nextRuns(clock: Clock, expression: string, count: number): number[]` with:

```ts
export interface Clock {
  nowMs(): number;
}
export function nextRuns(clock: Clock, expression: string, count: number): number[];
```

`expression` has five fields separated by one or more spaces (leading and trailing spaces are allowed): `minute hour day-of-month month day-of-week`, in UTC.
- Ranges: minute 0-59, hour 0-23, day-of-month 1-31, month 1-12, day-of-week 0-6 with 0 = Sunday.
- Each field is a comma-separated list of one or more items. An item is one of:
  - `*`: every value in the range;
  - `*/n`: every n-th value starting at the lowest value of the range;
  - `v`: one value;
  - `a-b`: every value from a to b inclusive;
  - `a-b/n`: a, a+n, a+2n, ... up to b inclusive.
- `n` must be a positive decimal integer (no leading zeros). `a`, `b`, and `v` must be non-negative decimal integers within the field range, without leading zeros unless the value is `0`. For a range, `a <= b`. `a/n` (a value with a step) is not allowed.
- Duplicate values are allowed and have no extra effect.
- A minute matches when all five fields match that UTC minute: minute, hour, month, day-of-month, AND day-of-week. Both day fields must match (there is no OR rule).
- Validate the expression first; any invalid expression throws `new Error("invalid expression")`.
- Then, if `count <= 0`, return `[]`.
- Otherwise return the next `count` matching UTC minute boundaries strictly after `clock.nowMs()`, in ascending order. Each value is an epoch-ms timestamp where `t % 60000 === 0` and `t > clock.nowMs()`.
- Search up to 4 years (`4 * 366 * 24 * 60` minutes) after now. If no matching time exists in that window, throw `new Error("no match")`.
- Read the current time only from `Clock`.

Examples:
- `now = 2026-01-05T10:07:30Z`, `"*/15 * * * *"`, count 3 -> `10:15:00Z`, `10:30:00Z`, `10:45:00Z` on the same day.
- `now = 2026-01-02T00:00:00Z`, `"0 0 * * *"`, count 1 -> `2026-01-03T00:00:00Z` (strictly after now).
- `now = 2026-01-01T00:00:00Z`, `"0 0 13 * 5"`, count 2 -> `2026-02-13T00:00:00Z`, `2026-03-13T00:00:00Z` (Friday the 13th: both day fields match).
- `now = 2025-03-01T00:00:00Z`, `"0 0 29 2 *"`, count 1 -> `2028-02-29T00:00:00Z`.
- `now = 2026-01-01T07:59:00Z`, `"5,35 8-10/2 * * *"`, count 4 -> `08:05`, `08:35`, `10:05`, `10:35` on the same day.
