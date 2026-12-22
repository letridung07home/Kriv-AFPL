# Alarm clock

Implement these functions and types:

```ts
export interface Clock {
  nowMs(): number;
}
export function msUntilNextAlarm(alarms: string[], clock: Clock): number | null;
```

Rules:
- Each alarm is a 24-hour `HH:MM` string: exactly 5 characters, a colon at index 2, digits elsewhere, `HH` from `00` to `23`, and `MM` from `00` to `59`. Any other string throws `new Error("invalid alarm")`.
- An empty `alarms` array returns `null`.
- Time of day is UTC. Read `now = clock.nowMs()` and compute `tod = ((now % 86400000) + 86400000) % 86400000` (milliseconds since UTC midnight).
- For each alarm, let `candidate = (HH * 60 + MM) * 60000`. If `candidate > tod`, the wait is `candidate - tod`; otherwise the wait is `candidate + 86400000 - tod`. An alarm exactly at the current time therefore waits until the next day.
- Return the smallest wait over all alarms. Duplicate alarms do not change the result.
- Read time only from the `Clock` argument.

Example: at `2024-01-01T10:00:00Z` (`now = 1704103200000`), alarms `["12:30", "09:00"]` give waits of `9000000` (to 12:30) and `82800000` (to 09:00 the next day), so the result is `9000000`.
