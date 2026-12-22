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

function findSession(store: SessionStore, user: string): Session | null {
  for (const session of store.sessions) {
    if (session.user === user) return session;
  }
  return null;
}

function checkTimeout(idleTimeoutMs: number): void {
  if (!Number.isInteger(idleTimeoutMs) || idleTimeoutMs <= 0) {
    throw new Error("invalid timeout");
  }
}

export function createSession(store: SessionStore, user: string, clock: Clock): void {
  const now = clock.nowMs();
  const existing = findSession(store, user);
  if (existing !== null) {
    existing.lastSeenMs = now;
  } else {
    store.sessions.push({ user, lastSeenMs: now });
  }
}

export function touchSession(store: SessionStore, user: string, clock: Clock): boolean {
  const existing = findSession(store, user);
  if (existing === null) return false;
  existing.lastSeenMs = clock.nowMs();
  return true;
}

export function isActive(
  store: SessionStore,
  user: string,
  idleTimeoutMs: number,
  clock: Clock,
): boolean {
  checkTimeout(idleTimeoutMs);
  const existing = findSession(store, user);
  if (existing === null) return false;
  return clock.nowMs() - existing.lastSeenMs < idleTimeoutMs;
}

export function activeUsers(
  store: SessionStore,
  idleTimeoutMs: number,
  clock: Clock,
): string[] {
  checkTimeout(idleTimeoutMs);
  const now = clock.nowMs();
  const users: string[] = [];
  for (const session of store.sessions) {
    if (now - session.lastSeenMs < idleTimeoutMs) {
      users.push(session.user);
    }
  }
  users.sort();
  return users;
}
