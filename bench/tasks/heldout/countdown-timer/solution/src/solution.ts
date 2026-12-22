export interface Clock {
  nowMs(): number;
}
export interface Timer {
  durationMs: number;
  remainingMs: number;
  running: boolean;
  startedAtMs: number;
}

function checkDuration(durationMs: number): void {
  if (!Number.isInteger(durationMs) || durationMs < 0) {
    throw new Error("invalid duration");
  }
}

export function createTimer(durationMs: number): Timer {
  checkDuration(durationMs);
  return { durationMs, remainingMs: durationMs, running: false, startedAtMs: 0 };
}

export function startTimer(timer: Timer, clock: Clock): void {
  if (timer.running) return;
  timer.running = true;
  timer.startedAtMs = clock.nowMs();
}

export function pauseTimer(timer: Timer, clock: Clock): void {
  if (!timer.running) return;
  const elapsed = clock.nowMs() - timer.startedAtMs;
  timer.remainingMs = Math.max(0, timer.remainingMs - elapsed);
  timer.running = false;
}

export function resetTimer(timer: Timer): void {
  timer.running = false;
  timer.remainingMs = timer.durationMs;
  timer.startedAtMs = 0;
}

export function timeLeft(timer: Timer, clock: Clock): number {
  if (!timer.running) return timer.remainingMs;
  const elapsed = clock.nowMs() - timer.startedAtMs;
  return Math.max(0, timer.remainingMs - elapsed);
}

export function isFinished(timer: Timer, clock: Clock): boolean {
  return timeLeft(timer, clock) === 0;
}
