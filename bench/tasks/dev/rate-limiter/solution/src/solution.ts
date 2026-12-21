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
  const now = clock.nowMs();
  const boundary = now - windowMs;
  let count = 0;
  for (const hit of limiter.hits) {
    if (hit > boundary && hit <= now) {
      count += 1;
    }
  }
  if (count >= limit) {
    return false;
  }
  limiter.hits.push(now);
  return true;
}
