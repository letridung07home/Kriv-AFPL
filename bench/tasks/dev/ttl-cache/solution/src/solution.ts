export interface Clock {
  nowMs(): number;
}
export interface CacheEntry {
  value: string;
  expiresAt: number;
}
export interface Cache {
  entries: Record<string, CacheEntry>;
}

export function cacheSet(
  cache: Cache,
  clock: Clock,
  key: string,
  value: string,
  ttlMs: number,
): void {
  cache.entries[key] = { value, expiresAt: clock.nowMs() + ttlMs };
}

export function cacheGet(cache: Cache, clock: Clock, key: string): string | null {
  const entry = cache.entries[key];
  if (!entry) return null;
  if (clock.nowMs() < entry.expiresAt) return entry.value;
  return null;
}
