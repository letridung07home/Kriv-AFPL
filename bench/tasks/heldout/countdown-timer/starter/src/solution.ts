export interface Clock {
  nowMs(): number;
}
export interface Timer {
  durationMs: number;
  remainingMs: number;
  running: boolean;
  startedAtMs: number;
}

export function createTimer(durationMs: number): Timer {
  return { durationMs: durationMs, remainingMs: 0, running: false, startedAtMs: 0 };
}

export function startTimer(timer: Timer, clock: Clock): void {
  void timer;
  void clock;
}

export function pauseTimer(timer: Timer, clock: Clock): void {
  void timer;
  void clock;
}

export function resetTimer(timer: Timer): void {
  void timer;
}

export function timeLeft(timer: Timer, clock: Clock): number {
  void timer;
  void clock;
  return 0;
}

export function isFinished(timer: Timer, clock: Clock): boolean {
  void timer;
  void clock;
  return false;
}
