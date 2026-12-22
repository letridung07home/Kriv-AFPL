export interface Clock {
  nowMs(): number;
}

export function msUntilNextAlarm(alarms: string[], clock: Clock): number | null {
  void alarms;
  void clock;
  return null;
}
