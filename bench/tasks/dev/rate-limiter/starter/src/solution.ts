export interface Clock {
  nowMs(): number;
}
export interface Limiter {
  hits: number[];
}

export function allowRequest(
  limiter: Limiter,
  clock: Clock,
  limit: number,
  windowMs: number,
): boolean {
  void limiter;
  void clock;
  void limit;
  void windowMs;
  return false;
}
