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

function purge(cache: LruCache, now: number): void {
  for (let i = cache.entries.length - 1; i >= 0; i -= 1) {
    if (now >= cache.entries[i].expiresAt) {
      cache.entries.splice(i, 1);
    }
  }
}

function removeKey(cache: LruCache, key: string): boolean {
  const index = cache.entries.findIndex((entry) => entry.key === key);
  if (index === -1) return false;
  cache.entries.splice(index, 1);
  return true;
}

export function lruSet(
  cache: LruCache,
  clock: Clock,
  key: string,
  value: string,
  ttlMs: number,
): void {
  const now = clock.nowMs();
  purge(cache, now);
  if (ttlMs <= 0) {
    removeKey(cache, key);
    return;
  }
  removeKey(cache, key);
  while (cache.entries.length >= cache.capacity) {
    cache.entries.shift();
  }
  cache.entries.push({ key, value, expiresAt: now + ttlMs });
}

export function lruGet(cache: LruCache, clock: Clock, key: string): string | null {
  const now = clock.nowMs();
  purge(cache, now);
  const index = cache.entries.findIndex((entry) => entry.key === key);
  if (index === -1) return null;
  const entry = cache.entries[index];
  cache.entries.splice(index, 1);
  cache.entries.push(entry);
  return entry.value;
}

export function lruDelete(cache: LruCache, clock: Clock, key: string): boolean {
  void clock;
  return removeKey(cache, key);
}
