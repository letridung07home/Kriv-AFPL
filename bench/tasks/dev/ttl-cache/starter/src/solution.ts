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
  void cache;
  void clock;
  void key;
  void value;
  void ttlMs;
}

export function cacheGet(cache: Cache, clock: Clock, key: string): string | null {
  void cache;
  void clock;
  void key;
  return null;
}
