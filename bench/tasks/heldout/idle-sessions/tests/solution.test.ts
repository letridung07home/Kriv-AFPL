import { test } from "node:test";
import assert from "node:assert/strict";
import { activeUsers, createSession, isActive, touchSession } from "../src/solution.ts";
import type { Clock, SessionStore } from "../src/solution.ts";

function clockAt(ms: number): Clock {
  return { nowMs: () => ms };
}

function emptyStore(): SessionStore {
  return { sessions: [] };
}

test("creates and touches sessions", () => {
  const store = emptyStore();
  createSession(store, "alice", clockAt(1000));
  createSession(store, "bob", clockAt(1500));
  createSession(store, "alice", clockAt(2000));
  assert.deepEqual(store.sessions, [
    { user: "alice", lastSeenMs: 2000 },
    { user: "bob", lastSeenMs: 1500 },
  ]);
  assert.equal(touchSession(store, "bob", clockAt(2500)), true);
  assert.deepEqual(store.sessions, [
    { user: "alice", lastSeenMs: 2000 },
    { user: "bob", lastSeenMs: 2500 },
  ]);
});

test("expires sessions at the idle boundary", () => {
  const store = emptyStore();
  createSession(store, "alice", clockAt(1000));
  assert.equal(isActive(store, "alice", 500, clockAt(1499)), true);
  assert.deepEqual(activeUsers(store, 500, clockAt(1499)), ["alice"]);
  assert.equal(isActive(store, "alice", 500, clockAt(1500)), false);
  assert.deepEqual(activeUsers(store, 500, clockAt(1500)), []);
  assert.equal(isActive(store, "alice", 500, clockAt(2000)), false);
});

test("lists active users in alphabetical order", () => {
  const store = emptyStore();
  createSession(store, "zoe", clockAt(0));
  createSession(store, "amy", clockAt(0));
  createSession(store, "mia", clockAt(0));
  assert.deepEqual(activeUsers(store, 1000, clockAt(500)), ["amy", "mia", "zoe"]);
  assert.equal(touchSession(store, "amy", clockAt(1000)), true);
  assert.deepEqual(activeUsers(store, 1000, clockAt(1200)), ["amy"]);
});

test("touch returns false for an unknown user", () => {
  const store = emptyStore();
  assert.equal(touchSession(store, "ghost", clockAt(100)), false);
  assert.deepEqual(store.sessions, []);
  createSession(store, "alice", clockAt(150));
  assert.equal(touchSession(store, "ghost", clockAt(200)), false);
  assert.deepEqual(store.sessions, [{ user: "alice", lastSeenMs: 150 }]);
});

test("create on an existing user updates the time without duplicates", () => {
  const store = emptyStore();
  createSession(store, "alice", clockAt(100));
  createSession(store, "bob", clockAt(200));
  createSession(store, "alice", clockAt(300));
  assert.equal(store.sessions.length, 2);
  assert.deepEqual(store.sessions, [
    { user: "alice", lastSeenMs: 300 },
    { user: "bob", lastSeenMs: 200 },
  ]);
});

test("rejects a non-positive timeout", () => {
  const store = emptyStore();
  createSession(store, "alice", clockAt(0));
  const bad = [0, -1, -100, 1.5, Number.NaN];
  for (const timeout of bad) {
    assert.throws(() => isActive(store, "alice", timeout, clockAt(100)), {
      message: "invalid timeout",
    });
    assert.throws(() => activeUsers(store, timeout, clockAt(100)), {
      message: "invalid timeout",
    });
  }
  assert.deepEqual(store.sessions, [{ user: "alice", lastSeenMs: 0 }]);
});
