# Idle session store

Implement these types and functions:

```kriv
type Session = { user: String, last_seen_ms: Int }

type SessionStore = { sessions: [Session] }

fn create_session(store: SessionStore, user: String) needs { time }
fn touch_session(store: SessionStore, user: String) -> Bool needs { time }
fn is_active(store: SessionStore, user: String, idle_timeout_ms: Int) -> Bool needs { time }
fn active_users(store: SessionStore, idle_timeout_ms: Int) -> [String] needs { time }
```

Rules:
- `idle_timeout_ms` must be a positive integer. `is_active` and `active_users` fail with `"invalid timeout"` when `idle_timeout_ms <= 0`.
- Read the current time only through `time.now_ms()`.
- `create_session`: if a session for `user` exists, set its `last_seen_ms` to the current time; otherwise append `Session { user: user, last_seen_ms: now }` to `store.sessions`. Sessions stay in the order in which each user was first created.
- `touch_session`: if a session for `user` exists, set its `last_seen_ms` to the current time and return `true`. Otherwise leave the store unchanged and return `false`.
- `is_active`: return `true` only when a session for `user` exists and `now - last_seen_ms < idle_timeout_ms`. At exactly `idle_timeout_ms` the session is inactive.
- `active_users`: return the names of all active users at the current time, sorted ascending (scalar order). Return `[]` when no user is active.
- `store` is a shared mutable struct and `store.sessions` is a shared mutable list: changes are visible to the caller.

Example with `idle_timeout_ms = 1000`:
- At `now = 1000`, `create_session(store, "alice")` stores `{ user: "alice", last_seen_ms: 1000 }`.
- At `now = 1500`, `touch_session(store, "alice")` updates `last_seen_ms` to 1500 and returns `true`.
- `is_active(store, "alice", 1000)` is `true` at 2499 and `false` at 2500.

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: all four functions declare `needs { time }` and read `time.now_ms()`. Tests set the time with `fake.clock(ms)` and call the functions without a clock argument.
- Kriv `Int` has no non-integer or non-finite values; the non-integer timeout cases in the TypeScript test are omitted. The fields `lastSeenMs` and the parameter `idleTimeoutMs` are named `last_seen_ms` and `idle_timeout_ms`.
- `active_users` sorts a `[String]` list with `List.sort()`, which orders strings by scalar order.
