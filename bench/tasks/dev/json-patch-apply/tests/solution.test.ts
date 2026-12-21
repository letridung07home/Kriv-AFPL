import { test } from "node:test";
import assert from "node:assert/strict";
import { applyPatch } from "../src/solution.ts";

test("applies add, replace, and remove on objects", () => {
  const doc = { a: 1, b: { c: 2 } };
  const result = applyPatch(doc, [
    { op: "add", path: "/b/d", value: 3 },
    { op: "replace", path: "/a", value: 5 },
    { op: "remove", path: "/b/c" },
  ]);
  assert.deepEqual(result, { ok: true, value: { a: 5, b: { d: 3 } } });
  assert.deepEqual(doc, { a: 1, b: { c: 2 } });
});

test("inserts into arrays, removes, replaces, and appends", () => {
  const result = applyPatch({ arr: [1, 2, 3] }, [
    { op: "replace", path: "/arr/1", value: 20 },
    { op: "add", path: "/arr/1", value: 9 },
    { op: "remove", path: "/arr/2" },
    { op: "add", path: "/arr/-", value: 4 },
  ]);
  assert.deepEqual(result, { ok: true, value: { arr: [1, 9, 3, 4] } });
});

test("decodes pointer escapes", () => {
  const doc = { "a/b": 1, "m~n": 2, "~1": 3 };
  const result = applyPatch(doc, [
    { op: "replace", path: "/a~1b", value: 10 },
    { op: "replace", path: "/m~0n", value: 20 },
    { op: "replace", path: "/~01", value: 30 },
    { op: "add", path: "/x~1y", value: 5 },
  ]);
  assert.deepEqual(result, {
    ok: true,
    value: { "a/b": 10, "m~n": 20, "~1": 30, "x/y": 5 },
  });
});

test("supports the root path", () => {
  assert.deepEqual(applyPatch({ x: 1 }, [{ op: "replace", path: "", value: [1, 2] }]), {
    ok: true,
    value: [1, 2],
  });
  assert.deepEqual(
    applyPatch({ x: 1 }, [
      { op: "replace", path: "", value: [1, 2] },
      { op: "add", path: "/-", value: 3 },
    ]),
    { ok: true, value: [1, 2, 3] },
  );
  assert.deepEqual(applyPatch(5, [{ op: "add", path: "", value: true }]), {
    ok: true,
    value: true,
  });
});

test("copies are deep and independent", () => {
  const doc = { a: { x: 1 }, b: null };
  const result = applyPatch(doc, [
    { op: "copy", from: "/a", path: "/b" },
    { op: "replace", path: "/b/x", value: 9 },
  ]);
  assert.deepEqual(result, { ok: true, value: { a: { x: 1 }, b: { x: 9 } } });
  assert.deepEqual(doc, { a: { x: 1 }, b: null });
  const appended = applyPatch({ a: 1, arr: [1, 2] }, [
    { op: "copy", from: "/a", path: "/arr/-" },
  ]);
  assert.deepEqual(appended, { ok: true, value: { a: 1, arr: [1, 2, 1] } });
});

test("moves values between objects and array positions", () => {
  const result = applyPatch({ a: 1, b: { c: 2 }, arr: [10, 20, 30] }, [
    { op: "move", from: "/a", path: "/b/a" },
    { op: "move", from: "/arr/0", path: "/arr/2" },
  ]);
  assert.deepEqual(result, { ok: true, value: { b: { c: 2, a: 1 }, arr: [20, 30, 10] } });
});

test("checks array bounds for add", () => {
  assert.deepEqual(
    applyPatch({ arr: [1, 2] }, [{ op: "add", path: "/arr/2", value: 9 }]),
    { ok: true, value: { arr: [1, 2, 9] } },
  );
  assert.deepEqual(
    applyPatch({ arr: [1, 2] }, [{ op: "add", path: "/arr/3", value: 9 }]),
    { ok: false, error: "index out of range" },
  );
});

test("reports invalid pointers", () => {
  const cases = [
    [{ op: "replace", path: "no-slash", value: 1 }, "invalid pointer"],
    [{ op: "replace", path: "/a~2", value: 1 }, "invalid pointer"],
    [{ op: "replace", path: "/a~", value: 1 }, "invalid pointer"],
    [{ op: "replace", path: "/arr/01", value: 2 }, "invalid pointer"],
    [{ op: "replace", path: "/arr/x", value: 2 }, "invalid pointer"],
    [{ op: "replace", path: "/arr/-", value: 2 }, "invalid pointer"],
    [{ op: "remove", path: "/arr/-" }, "invalid pointer"],
    [{ op: "copy", from: "a", path: "/arr/0" }, "invalid pointer"],
  ] as const;
  for (const [op, error] of cases) {
    assert.deepEqual(
      applyPatch({ a: 1, arr: [1] }, [op]),
      { ok: false, error },
      JSON.stringify(op),
    );
  }
});

test("reports missing paths and invalid operations", () => {
  const cases: [{ op: string; path: string; from?: string; value?: unknown }, string][] = [
    [{ op: "remove", path: "/missing" }, "not found"],
    [{ op: "replace", path: "/arr/5", value: 1 }, "not found"],
    [{ op: "copy", from: "/nope", path: "/b" }, "not found"],
    [{ op: "move", from: "/nope", path: "/b" }, "not found"],
    [{ op: "replace", path: "/a/b", value: 1 }, "not found"],
    [{ op: "remove", path: "" }, "invalid operation"],
    [{ op: "replace", path: "" }, "invalid operation"],
    [{ op: "add", path: "/a" }, "invalid operation"],
    [{ op: "test", path: "/a", value: 1 }, "invalid operation"],
    [{ op: "copy", path: "/b" }, "invalid operation"],
    [{ op: "move", path: "/b" }, "invalid operation"],
  ];
  for (const [op, error] of cases) {
    assert.deepEqual(
      applyPatch({ a: 1, arr: [1] }, [op as never]),
      { ok: false, error },
      JSON.stringify(op),
    );
  }
});

test("rejects moving a value into its own child", () => {
  assert.deepEqual(applyPatch({ a: { b: 1 } }, [{ op: "move", from: "/a", path: "/a/b" }]), {
    ok: false,
    error: "move into child",
  });
  assert.deepEqual(applyPatch({ a: 1 }, [{ op: "move", from: "", path: "/x" }]), {
    ok: false,
    error: "move into child",
  });
});

test("stops at the first error and proves atomicity", () => {
  const doc = { a: 1 };
  const ops = [
    { op: "replace", path: "/a", value: 2 },
    { op: "remove", path: "/nope" },
  ];
  const result = applyPatch(doc, ops);
  assert.deepEqual(result, { ok: false, error: "not found" });
  assert.deepEqual(doc, { a: 1 });
  assert.deepEqual(ops, [
    { op: "replace", path: "/a", value: 2 },
    { op: "remove", path: "/nope" },
  ]);
});
