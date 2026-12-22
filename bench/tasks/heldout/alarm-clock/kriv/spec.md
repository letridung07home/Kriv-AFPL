# Alarm clock

Implement this function:

```kriv
fn ms_until_next_alarm(alarms: [String]) -> Int | Null needs { time }
```

Rules:
- Each alarm is a 24-hour `HH:MM` string: exactly 5 characters, a colon at index 2, digits elsewhere, `HH` from `00` to `23`, and `MM` from `00` to `59`. Any other string fails with `"invalid alarm"`.
- An empty `alarms` list returns `null`.
- Time of day is UTC. Read `now = time.now_ms()` and compute `tod = now % 86400000`; if `tod < 0`, add `86400000`.
- For each alarm, let `candidate = (HH * 60 + MM) * 60000`. If `candidate > tod`, the wait is `candidate - tod`; otherwise the wait is `candidate + 86400000 - tod`. An alarm exactly at the current time therefore waits until the next day.
- Return the smallest wait over all alarms. Duplicate alarms do not change the result.
- Read time only through `time.now_ms()`.

Example: at `2024-01-01T10:00:00Z` (`now = 1704103200000`), alarms `["12:30", "09:00"]` give waits of `9000000` (to 12:30) and `82800000` (to 09:00 the next day), so the result is `9000000`.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: `ms_until_next_alarm` declares `needs { time }` and reads `time.now_ms()`. Tests set the time with `fake.clock(ms)` and call the function without a clock argument.
- Kriv `String` indexing returns a one-scalar `String`, and `str.parse_int` parses the `HH` and `MM` parts. The return type is `Int | Null`.
