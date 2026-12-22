export interface Clock {
  nowMs(): number;
}

export interface WeeklyWindow {
  day: number;
  startMinute: number;
  endMinute: number;
}

export function waitUntilOpen(_clock: Clock, _windows: WeeklyWindow[]): number {
  return -1;
}
