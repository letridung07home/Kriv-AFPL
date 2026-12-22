# Wait until a business-hours window opens

Implement this type and function:

```kriv
type WeeklyWindow = { day: Int, start_minute: Int, end_minute: Int }

fn wait_until_open(windows: [WeeklyWindow]) -> Int needs { time }
```

Rules:
- `time.now_ms()` gives the current UTC time in milliseconds (a non-negative integer).
- The week uses day numbers 1 to 7: 1 = Monday, 2 = Tuesday, ..., 7 = Sunday.
- `start_minute` and `end_minute` are minutes from midnight UTC (0 to 1440), with `0 <= start_minute < end_minute`.
- A window is open at time `now` when `window.day` is today's weekday and `start_minute * 60000 <= tod_ms < end_minute * 60000`, where `tod_ms` is the time since midnight UTC.
- Return `0` when any window is open at `now`.
- Otherwise return the smallest positive number of milliseconds until the start of the next window within the next 7 days. This includes later windows today and the next week's copy of today's windows.
- `windows` must be non-empty. Every window must have `day` from 1 to 7, `start_minute` and `end_minute` from 0 to 1440, and `start_minute < end_minute`. Otherwise fail with `"invalid schedule"`.
- Read time only through `time.now_ms()`.

Example with one window, Monday (day 1) 09:00-17:00:
- Monday 08:30 -> 1800000 ms (30 minutes).
- Monday 12:00 -> 0.
- Monday 17:00 -> 576000000 ms (to next Monday 09:00).

## Kriv translation notes

- The TypeScript baseline passes a `Clock` interface. Kriv v0 has no interfaces, so this task uses the `time` capability: `wait_until_open` declares `needs { time }` and reads `time.now_ms()`. Tests set the time with `fake.clock(ms)`.
- `Int` is always an integer, so the TypeScript checks for non-integer `day` and `start_minute` cannot be written in Kriv. The invalid-schedule test keeps every case that can be expressed in Kriv.
