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

export function createSession(store: SessionStore, user: string, clock: Clock): void {
  void store;
  void user;
  void clock;
}

export function touchSession(store: SessionStore, user: string, clock: Clock): boolean {
  void store;
  void user;
  void clock;
  return false;
}

export function isActive(
  store: SessionStore,
  user: string,
  idleTimeoutMs: number,
  clock: Clock,
): boolean {
  void store;
  void user;
  void idleTimeoutMs;
  void clock;
  return false;
}

export function activeUsers(
  store: SessionStore,
  idleTimeoutMs: number,
  clock: Clock,
): string[] {
  void store;
  void idleTimeoutMs;
  void clock;
  return [];
}
