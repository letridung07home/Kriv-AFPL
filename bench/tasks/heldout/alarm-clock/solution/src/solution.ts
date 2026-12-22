export interface Clock {
  nowMs(): number;
}

function isDigits(text: string): boolean {
  for (const ch of text) {
    if (ch < "0" || ch > "9") {
      return false;
    }
  }
  return true;
}

function parseAlarm(alarm: string): number {
  if (alarm.length !== 5 || alarm[2] !== ":") {
    throw new Error("invalid alarm");
  }
  const hhText = alarm.slice(0, 2);
  const mmText = alarm.slice(3, 5);
  if (!isDigits(hhText) || !isDigits(mmText)) {
    throw new Error("invalid alarm");
  }
  const hh = Number(hhText);
  const mm = Number(mmText);
  if (hh > 23 || mm > 59) {
    throw new Error("invalid alarm");
  }
  return hh * 60 + mm;
}

export function msUntilNextAlarm(alarms: string[], clock: Clock): number | null {
  if (alarms.length === 0) {
    return null;
  }
  const now = clock.nowMs();
  const dayMs = 86400000;
  const tod = ((now % dayMs) + dayMs) % dayMs;
  let best: number | null = null;
  for (const alarm of alarms) {
    const candidate = parseAlarm(alarm) * 60000;
    const wait = candidate > tod ? candidate - tod : candidate + dayMs - tod;
    if (best === null || wait < best) {
      best = wait;
    }
  }
  return best;
}
