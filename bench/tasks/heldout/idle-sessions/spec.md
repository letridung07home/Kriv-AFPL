# Idle session store

Implement these functions and types:

```ts
export interface Clock {
  nowMs(): number;
}
export interface Session {
  user: string;
  lastSeenMs: number;
}
export interface SessionStore {
  sessions: Session[];
}
export function createSession(store: SessionStore, user: string, clock: Clock): void;
export function touchSession(store: SessionStore, user: string, clock: Clock): boolean;
export function isActive(store: SessionStore, user: string, idleTimeoutMs: number, clock: Clock): boolean;
export function activeUsers(store: SessionStore, idleTimeoutMs: number, clock: Clock): string[];
```

Rules:
- `idleTimeoutMs` must be a positive integer. `isActive` and `activeUsers` throw `new Error("invalid timeout")` for any other value.
- Read the current time only from `clock.nowMs()`.
- `createSession`: if a session for `user` exists, set its `lastSeenMs` to the current time; otherwise append `{ user, lastSeenMs: now }` to `store.sessions`. Sessions stay in the order in which each user was first created.
- `touchSession`: if a session for `user` exists, set its `lastSeenMs` to the current time and return `true`. Otherwise leave the store unchanged and return `false`.
- `isActive`: return `true` only when a session for `user` exists and `now - lastSeenMs < idleTimeoutMs`. At exactly `idleTimeoutMs` the session is inactive.
- `activeUsers`: return the names of all active users at the current time, sorted ascending (scalar order). Return `[]` when no user is active.

Example with `idleTimeoutMs = 1000`:
- At `now = 1000`, `createSession(store, "alice", clock)` stores `{ user: "alice", lastSeenMs: 1000 }`.
- At `now = 1500`, `touchSession(store, "alice", clock)` updates `lastSeenMs` to 1500 and returns `true`.
- `isActive(store, "alice", 1000, clock)` is `true` at 2499 and `false` at 2500.
