# LRU cache with TTL

Implement these functions and types:

```ts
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
export function lruSet(cache: LruCache, clock: Clock, key: string, value: string, ttlMs: number): void;
export function lruGet(cache: LruCache, clock: Clock, key: string): string | null;
export function lruDelete(cache: LruCache, clock: Clock, key: string): boolean;
```

Rules:
- `cache.capacity` is a positive integer. `cache.entries` is ordered from least recently used (first) to most recently used (last).
- An entry is expired when `clock.nowMs() >= entry.expiresAt`. "Purge" means remove all expired entries, keeping the order of the remaining entries.
- `lruGet`: purge first. If no entry has the key, return `null`. Otherwise move that entry to the end (most recently used) and return its value.
- `lruSet`: purge first.
  - If `ttlMs <= 0`: remove any existing entry with the same key and return without adding an entry and without evicting anything else.
  - Otherwise: remove any existing entry with the same key, then while `entries.length >= capacity` remove the first entry, then append `{ key, value, expiresAt: clock.nowMs() + ttlMs }` at the end.
- `lruDelete`: if an entry with the key exists (expired or not), remove it and return `true`; otherwise return `false`. It does not purge other entries.
- Read time only from the `Clock` argument. Return stored values exactly as given, including `""`.

Example with capacity 2 at `now = 0`:
- `lruSet` `"a"` = `"1"`, `lruSet` `"b"` = `"2"`: entries `[a, b]`.
- `lruGet` `"a"` returns `"1"` and entries become `[b, a]`.
- `lruSet` `"c"` = `"3"` evicts `"b"`: entries `[a, c]`.
