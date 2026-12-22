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
  if (
    !Number.isInteger(capacity) ||
    capacity <= 0 ||
    !Number.isInteger(refillPerTick) ||
    refillPerTick <= 0 ||
    !Number.isInteger(tickMs) ||
    tickMs <= 0
  ) {
    throw new Error("invalid bucket");
  }
  const now = clock.nowMs();
  const elapsed = now - bucket.lastRefillMs;
  if (elapsed >= tickMs) {
    const ticks = Math.floor(elapsed / tickMs);
    bucket.tokens = Math.min(capacity, bucket.tokens + ticks * refillPerTick);
    bucket.lastRefillMs = bucket.lastRefillMs + ticks * tickMs;
  }
  if (bucket.tokens > 0) {
    bucket.tokens -= 1;
    return true;
  }
  return false;
}
