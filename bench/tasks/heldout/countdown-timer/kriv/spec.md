# Countdown timer

Implement these types and functions:

```kriv
type Timer = { duration_ms: Int, remaining_ms: Int, running: Bool, started_at_ms: Int }

fn create_timer(duration_ms: Int) -> Timer
fn start_timer(timer: Timer) needs { time }
fn pause_timer(timer: Timer) needs { time }
fn reset_timer(timer: Timer)
fn time_left(timer: Timer) -> Int needs { time }
fn is_finished(timer: Timer) -> Bool needs { time }
```

Rules:
- `duration_ms` must be a non-negative integer. A negative value fails with `"invalid duration"`.
- `create_timer` returns a paused timer: `duration_ms`, `remaining_ms = duration_ms`, `running = false`, `started_at_ms = 0`.
- `start_timer`: if the timer is not running, set `running = true` and `started_at_ms = time.now_ms()`. If it is already running, do nothing.
- `pause_timer`: if the timer is running, let `elapsed = time.now_ms() - started_at_ms`, set `remaining_ms = max(0, remaining_ms - elapsed)`, and set `running = false`. If it is already paused, do nothing.
- `reset_timer`: set `running = false`, `remaining_ms = duration_ms`, and `started_at_ms = 0`.
- `time_left`: when running, return `max(0, remaining_ms - (time.now_ms() - started_at_ms))`; when paused, return `remaining_ms`.
- `is_finished`: return `time_left(timer) == 0`.
- Read time only through `time.now_ms()`.
- `timer` is a shared mutable struct: changes are visible to the caller.

Example with a 1000 ms timer:
- At `now = 0`, `start_timer(timer)`: `time_left` is 1000 at `0` and 700 at `300`.
- At `now = 300`, `pause_timer(timer)` stores `remaining_ms = 700`; `time_left` stays 700 at any later time while paused.
- At `now = 1000`, `start_timer(timer)` resumes; `time_left` is 500 at `1200` and 0 at `1700`.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: `start_timer`, `pause_timer`, `time_left`, and `is_finished` declare `needs { time }` and read `time.now_ms()`. Tests set the time with `fake.clock(ms)` and call these functions without a clock argument.
- Kriv `Int` has no non-integer or non-finite values; the extra invalid duration cases in the TypeScript test are omitted. The fields `durationMs`, `remainingMs`, and `startedAtMs` are named `duration_ms`, `remaining_ms`, and `started_at_ms`.
