# TTL cache

Implement these functions and types:

```kriv
type CacheEntry = { value: String, expires_at: Int }

type Cache = { entries: Map<CacheEntry> }

fn cache_set(cache: Cache, key: String, value: String, ttl_ms: Int) needs { time }
fn cache_get(cache: Cache, key: String) -> String | Null needs { time }
```

Rules:
- `cache_set` stores `value` under `key` with `expires_at = time.now_ms() + ttl_ms`. It always replaces an existing entry for that key.
- `cache_get` returns the stored value only when the key exists and `time.now_ms() < expires_at`. At `now == expires_at` the entry is expired.
- `cache_get` returns `null` for a missing or expired key. It does not change the cache.
- `ttl_ms` may be zero or negative, which makes the new entry expire immediately.
- Keys are non-empty strings. Read the time only through `time.now_ms()`.
- `cache.entries` is a `Map<CacheEntry>` with String keys.

Examples:
- At `now = 1000`, `cache_set(cache, "k", "a", 500)` stores `{ value: "a", expires_at: 1500 }`.
- `cache_get(cache, "k")` returns `"a"` at 1000 and 1499, and `null` at 1500.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: `cache_set` and `cache_get` declare `needs { time }` and read `time.now_ms()`.
- The field `expiresAt` is named `expires_at`; the `Record<string, CacheEntry>` is a `Map<CacheEntry>`.
