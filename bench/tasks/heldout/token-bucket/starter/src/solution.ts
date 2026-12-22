export interface Clock {
  nowMs(): number;
}
export interface Bucket {
  tokens: number;
  lastRefillMs: number;
}

export function takeToken(
  bucket: Bucket,
  clock: Clock,
  capacity: number,
  refillPerTick: number,
  tickMs: number,
): boolean {
  void bucket;
  void clock;
  void capacity;
  void refillPerTick;
  void tickMs;
  return false;
}
