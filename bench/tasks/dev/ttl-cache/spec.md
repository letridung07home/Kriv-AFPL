# TTL cache

Implement these functions and types:

```ts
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
export function cacheSet(cache: Cache, clock: Clock, key: string, value: string, ttlMs: number): void;
export function cacheGet(cache: Cache, clock: Clock, key: string): string | null;
```

Rules:
- `cacheSet` stores `value` under `key` with `expiresAt = clock.nowMs() + ttlMs`. It always replaces an existing entry for that key.
- `cacheGet` returns the stored value only when the key exists and `clock.nowMs() < expiresAt`. At `now === expiresAt` the entry is expired.
- `cacheGet` returns `null` for a missing or expired key. It does not change the cache.
- `ttlMs` may be zero or negative, which makes the new entry expire immediately.
- Keys are non-empty strings. Read the time only from the `Clock` argument.

Examples:
- At `now = 1000`, `cacheSet(cache, clock, "k", "a", 500)` stores `{ value: "a", expiresAt: 1500 }`.
- `cacheGet(cache, clock, "k")` returns `"a"` at 1000 and 1499, and `null` at 1500.
