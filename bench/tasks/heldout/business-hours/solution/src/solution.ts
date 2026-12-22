export interface Clock {
  nowMs(): number;
}

export interface WeeklyWindow {
  day: number;
  startMinute: number;
  endMinute: number;
}

const DAY_MS = 86_400_000;
const MINUTE_MS = 60_000;

export function waitUntilOpen(clock: Clock, windows: WeeklyWindow[]): number {
  if (windows.length === 0) {
    throw new Error("invalid schedule");
  }
  for (const w of windows) {
    const validDay = Number.isInteger(w.day) && w.day >= 1 && w.day <= 7;
    const validMinutes =
      Number.isInteger(w.startMinute) &&
      Number.isInteger(w.endMinute) &&
      w.startMinute >= 0 &&
      w.endMinute <= 1440 &&
      w.startMinute < w.endMinute;
    if (!validDay || !validMinutes) {
      throw new Error("invalid schedule");
    }
  }
  const now = clock.nowMs();
  const daysSinceEpoch = Math.floor(now / DAY_MS);
  const today = (((daysSinceEpoch + 3) % 7) + 7) % 7 + 1;
  const todMs = ((now % DAY_MS) + DAY_MS) % DAY_MS;
  for (const w of windows) {
    if (w.day === today) {
      const start = w.startMinute * MINUTE_MS;
      const end = w.endMinute * MINUTE_MS;
      if (start <= todMs && todMs < end) {
        return 0;
      }
    }
  }
  let best: number | null = null;
  for (const w of windows) {
    const deltaDays = (w.day - today + 7) % 7;
    const startOffset = deltaDays * DAY_MS + w.startMinute * MINUTE_MS;
    const wait =
      startOffset > todMs ? startOffset - todMs : startOffset + 7 * DAY_MS - todMs;
    if (best === null || wait < best) {
      best = wait;
    }
  }
  if (best === null) {
    throw new Error("invalid schedule");
  }
  return best;
}
