# LRU cache with TTL

Implement these functions and types:

```kriv
type LruEntry = { key: String, value: String, expires_at: Int }

type LruCache = { capacity: Int, entries: [LruEntry] }

fn lru_set(cache: LruCache, key: String, value: String, ttl_ms: Int) needs { time }
fn lru_get(cache: LruCache, key: String) -> String | Null needs { time }
fn lru_delete(cache: LruCache, key: String) -> Bool
```

Rules:
- `cache.capacity` is a positive integer. `cache.entries` is ordered from least recently used (first) to most recently used (last).
- An entry is expired when `time.now_ms() >= entry.expires_at`. "Purge" means remove all expired entries, keeping the order of the remaining entries.
- `lru_get`: purge first. If no entry has the key, return `null`. Otherwise move that entry to the end (most recently used) and return its value.
- `lru_set`: purge first.
  - If `ttl_ms <= 0`: remove any existing entry with the same key and return without adding an entry and without evicting anything else.
  - Otherwise: remove any existing entry with the same key, then while `entries.len >= capacity` remove the first entry, then append `LruEntry { key: key, value: value, expires_at: time.now_ms() + ttl_ms }` at the end.
- `lru_delete`: if an entry with the key exists (expired or not), remove it and return `true`; otherwise return `false`. It does not purge other entries. It does not read the clock.
- Read time only through `time.now_ms()`.
- Return stored values exactly as given, including `""`.
- `cache.entries` is a shared mutable list: these functions change the caller's `LruCache`.

Example with capacity 2 at `now = 0`:
- `lru_set` `"a"` = `"1"`, `lru_set` `"b"` = `"2"`: entries `[a, b]`.
- `lru_get` `"a"` returns `"1"` and entries become `[b, a]`.
- `lru_set` `"c"` = `"3"` evicts `"b"`: entries `[a, c]`.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: `lru_set` and `lru_get` declare `needs { time }`; `lru_delete` never reads the clock and is pure.
- The field `expiresAt` is named `expires_at`.
