import { test } from "node:test";
import assert from "node:assert/strict";
import { criticalPath } from "../src/solution.ts";
import type { Job } from "../src/solution.ts";

function job(id: string, duration: number, deps: string[]): Job {
  return { id, duration, deps };
}

test("follows the documented example", () => {
  const jobs = [job("a", 3, []), job("b", 2, ["a"]), job("c", 4, ["a"]), job("d", 5, ["b", "c"])];
  assert.deepEqual(criticalPath(jobs), { duration: 12, path: ["a", "c", "d"] });
});

test("finds the longest chain in a diamond", () => {
  const jobs = [
    job("root", 1, []),
    job("left", 2, ["root"]),
    job("right", 10, ["root"]),
    job("join", 1, ["left", "right"]),
  ];
  assert.deepEqual(criticalPath(jobs), { duration: 12, path: ["root", "right", "join"] });
});

test("handles disconnected components", () => {
  const tie = [job("a", 2, []), job("b", 3, ["a"]), job("x", 4, []), job("y", 1, ["x"])];
  assert.deepEqual(criticalPath(tie), { duration: 5, path: ["a", "b"] });
  const longer = [job("a", 2, []), job("b", 3, ["a"]), job("x", 4, []), job("y", 1, ["x"]), job("z", 1, ["y"])];
  assert.deepEqual(criticalPath(longer), { duration: 6, path: ["x", "y", "z"] });
});

test("handles zero-duration jobs and prefix tie-break", () => {
  const jobs = [job("z", 0, []), job("a", 0, ["z"]), job("b", 5, [])];
  assert.deepEqual(criticalPath(jobs), { duration: 5, path: ["b"] });
  const zeros = [job("z", 0, []), job("a", 0, ["z"]), job("m", 0, []), job("n", 0, ["m"])];
  assert.deepEqual(criticalPath(zeros), { duration: 0, path: ["m"] });
});

test("breaks duration ties lexicographically", () => {
  const roots = [job("b", 3, []), job("a", 3, [])];
  assert.deepEqual(criticalPath(roots), { duration: 3, path: ["a"] });
  const branches = [job("r", 1, []), job("b", 5, ["r"]), job("a", 5, ["r"])];
  assert.deepEqual(criticalPath(branches), { duration: 6, path: ["r", "a"] });
  const join = [
    job("r", 1, []),
    job("b", 3, ["r"]),
    job("a", 3, ["r"]),
    job("join", 1, ["a", "b"]),
  ];
  assert.deepEqual(criticalPath(join), { duration: 5, path: ["r", "a", "join"] });
});

test("rejects unknown and duplicate dependencies", () => {
  assert.throws(() => criticalPath([job("a", 1, ["missing"])]), {
    message: "unknown dependency: missing",
  });
  assert.throws(
    () => criticalPath([job("a", 1, []), job("b", 2, ["a", "a"])]),
    { message: "duplicate dependency: a" },
  );
  assert.throws(() => criticalPath([job("a", 1, ["nope", "nope"])]), {
    message: "unknown dependency: nope",
  });
});

test("rejects cycles", () => {
  assert.throws(() => criticalPath([job("a", 1, ["a"])]), { message: "cycle" });
  assert.throws(
    () => criticalPath([job("a", 1, ["b"]), job("b", 1, ["a"])]),
    { message: "cycle" },
  );
  assert.throws(
    () =>
      criticalPath([
        job("r", 1, []),
        job("a", 1, ["r", "c"]),
        job("b", 1, ["a"]),
        job("c", 1, ["b"]),
      ]),
    { message: "cycle" },
  );
  assert.throws(
    () => criticalPath([job("ok", 1, []), job("x", 1, ["y"]), job("y", 1, ["x"])]),
    { message: "cycle" },
  );
});

test("validates ids and durations in input order", () => {
  assert.throws(() => criticalPath([job("", 1, [])]), { message: "invalid id" });
  assert.throws(() => criticalPath([job("a", -1, [])]), { message: "invalid duration" });
  assert.throws(
    () => criticalPath([job("a", 1, []), job("b", 2, []), job("a", 3, [])]),
    { message: "duplicate id" },
  );
  assert.throws(() => criticalPath([job("", -1, [])]), { message: "invalid id" });
  assert.throws(
    () => criticalPath([job("a", 1, []), job("a", -1, [])]),
    { message: "invalid duration" },
  );
});

test("handles empty and single-job inputs", () => {
  assert.deepEqual(criticalPath([]), { duration: 0, path: [] });
  assert.deepEqual(criticalPath([job("only", 7, [])]), { duration: 7, path: ["only"] });
  assert.deepEqual(criticalPath([job("zero", 0, [])]), { duration: 0, path: ["zero"] });
});
