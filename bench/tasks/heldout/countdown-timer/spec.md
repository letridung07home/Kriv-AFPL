# Countdown timer

Implement these functions and types:

```ts
export interface Clock {
  nowMs(): number;
}
export interface Timer {
  durationMs: number;
  remainingMs: number;
  running: boolean;
  startedAtMs: number;
}
export function createTimer(durationMs: number): Timer;
export function startTimer(timer: Timer, clock: Clock): void;
export function pauseTimer(timer: Timer, clock: Clock): void;
export function resetTimer(timer: Timer): void;
export function timeLeft(timer: Timer, clock: Clock): number;
export function isFinished(timer: Timer, clock: Clock): boolean;
```

Rules:
- `durationMs` must be a non-negative integer. Any other value throws `new Error("invalid duration")`.
- `createTimer` returns a paused timer: `durationMs`, `remainingMs = durationMs`, `running = false`, `startedAtMs = 0`.
- `startTimer`: if the timer is not running, set `running = true` and `startedAtMs = clock.nowMs()`. If it is already running, do nothing.
- `pauseTimer`: if the timer is running, let `elapsed = clock.nowMs() - startedAtMs`, set `remainingMs = max(0, remainingMs - elapsed)`, and set `running = false`. If it is already paused, do nothing.
- `resetTimer`: set `running = false`, `remainingMs = durationMs`, and `startedAtMs = 0`.
- `timeLeft`: when running, return `max(0, remainingMs - (clock.nowMs() - startedAtMs))`; when paused, return `remainingMs`.
- `isFinished`: return `timeLeft(timer, clock) === 0`.
- Read time only from the `Clock` argument.

Example with a 1000 ms timer:
- At `now = 0`, `startTimer(timer, clock)`: `timeLeft` is 1000 at `0` and 700 at `300`.
- At `now = 300`, `pauseTimer(timer, clock)` stores `remainingMs = 700`; `timeLeft` stays 700 at any later time while paused.
- At `now = 1000`, `startTimer(timer, clock)` resumes; `timeLeft` is 500 at `1200` and 0 at `1700`.
