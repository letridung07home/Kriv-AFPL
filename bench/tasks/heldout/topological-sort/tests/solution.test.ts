import { test } from "node:test";
import assert from "node:assert/strict";
import { topoSort } from "../src/solution.ts";

test("orders a simple graph", () => {
  const edges = [
    { fromNode: 0, toNode: 1 },
    { fromNode: 0, toNode: 2 },
    { fromNode: 1, toNode: 3 },
    { fromNode: 2, toNode: 3 },
  ];
  assert.deepEqual(topoSort(4, edges), [0, 1, 2, 3]);
});

test("breaks ties by smallest node", () => {
  const edges = [
    { fromNode: 3, toNode: 1 },
    { fromNode: 2, toNode: 0 },
  ];
  assert.deepEqual(topoSort(4, edges), [2, 0, 3, 1]);
});

test("ignores duplicate edges", () => {
  const edges = [
    { fromNode: 0, toNode: 2 },
    { fromNode: 0, toNode: 2 },
    { fromNode: 1, toNode: 2 },
  ];
  assert.deepEqual(topoSort(3, edges), [0, 1, 2]);
});

test("returns null on a cycle", () => {
  assert.equal(
    topoSort(2, [
      { fromNode: 0, toNode: 1 },
      { fromNode: 1, toNode: 0 },
    ]),
    null,
  );
  assert.equal(topoSort(3, [{ fromNode: 2, toNode: 2 }]), null);
  assert.equal(
    topoSort(3, [
      { fromNode: 0, toNode: 1 },
      { fromNode: 1, toNode: 2 },
      { fromNode: 2, toNode: 0 },
    ]),
    null,
  );
});

test("handles empty graphs and invalid input", () => {
  assert.deepEqual(topoSort(0, []), []);
  assert.deepEqual(topoSort(3, []), [0, 1, 2]);
  assert.throws(() => topoSort(-1, []), { message: "invalid n" });
  assert.throws(() => topoSort(1.5, []), { message: "invalid n" });
  assert.throws(() => topoSort(3, [{ fromNode: 3, toNode: 0 }]), { message: "invalid edge" });
  assert.throws(() => topoSort(3, [{ fromNode: -1, toNode: 0 }]), { message: "invalid edge" });
  assert.throws(() => topoSort(3, [{ fromNode: 0, toNode: 3 }]), { message: "invalid edge" });
  assert.throws(() => topoSort(3, [{ fromNode: 0, toNode: -1 }]), { message: "invalid edge" });
});
