export interface Clock {
  nowMs(): number;
}

export function daysUntilBirthday(clock: Clock, birthDate: string): number {
  void clock;
  void birthDate;
  return 0;
}
