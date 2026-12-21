export interface Clock {
  nowMs(): number;
}

export function nextRuns(clock: Clock, expression: string, count: number): number[] {
  void clock;
  void expression;
  void count;
  return [];
}
