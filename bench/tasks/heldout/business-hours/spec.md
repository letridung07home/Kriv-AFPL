# Wait until a business-hours window opens

Implement these functions and types:

```ts
export interface Clock {
  nowMs(): number;
}
export interface WeeklyWindow {
  day: number;
  startMinute: number;
  endMinute: number;
}
export function waitUntilOpen(clock: Clock, windows: WeeklyWindow[]): number;
```

Rules:
- `clock.nowMs()` gives the current UTC time in milliseconds (a non-negative integer).
- The week uses day numbers 1 to 7: 1 = Monday, 2 = Tuesday, ..., 7 = Sunday.
- `startMinute` and `endMinute` are minutes from midnight UTC (0 to 1440), with `0 <= startMinute < endMinute`.
- A window is open at time `now` when `window.day` is today's weekday and `startMinute * 60000 <= todMs < endMinute * 60000`, where `todMs` is the time since midnight UTC.
- Return `0` when any window is open at `now`.
- Otherwise return the smallest positive number of milliseconds until the start of the next window within the next 7 days. This includes later windows today and the next week's copy of today's windows.
- `windows` must be non-empty. Every window must have an integer `day` from 1 to 7, integer `startMinute` and `endMinute` from 0 to 1440, and `startMinute < endMinute`. Otherwise throw `new Error("invalid schedule")`.
- Read time only from the `Clock` argument.

Example with one window, Monday (day 1) 09:00-17:00:
- Monday 08:30 -> 1800000 ms (30 minutes).
- Monday 12:00 -> 0.
- Monday 17:00 -> 576000000 ms (to next Monday 09:00).
