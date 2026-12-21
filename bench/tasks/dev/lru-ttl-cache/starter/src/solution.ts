export interface Clock {
  nowMs(): number;
}
export interface LruEntry {
  key: string;
  value: string;
  expiresAt: number;
}
export interface LruCache {
  capacity: number;
  entries: LruEntry[];
}

export function lruSet(
  cache: LruCache,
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

export function lruGet(cache: LruCache, clock: Clock, key: string): string | null {
  void cache;
  void clock;
  void key;
  return null;
}

export function lruDelete(cache: LruCache, clock: Clock, key: string): boolean {
  void cache;
  void clock;
  void key;
  return false;
}
