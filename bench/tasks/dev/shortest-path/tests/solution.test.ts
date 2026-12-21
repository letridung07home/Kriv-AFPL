import { test } from "node:test";
import assert from "node:assert/strict";
import { shortestPath } from "../src/solution.ts";

test("returns 0 when start equals goal", () => {
  assert.equal(shortestPath([], "A", "A"), 0);
  assert.equal(
    shortestPath(
      [
        { from: "A", to: "B" },
        { from: "B", to: "A" },
      ],
      "B",
      "B",
    ),
    0,
  );
});

test("finds the shortest number of edges", () => {
  const edges = [
    { from: "A", to: "B" },
    { from: "B", to: "C" },
    { from: "C", to: "D" },
  ];
  assert.equal(shortestPath(edges, "A", "D"), 3);
  assert.equal(shortestPath(edges, "B", "C"), 1);
});

test("prefers a direct edge over a longer path", () => {
  const edges = [
    { from: "A", to: "B" },
    { from: "B", to: "C" },
    { from: "A", to: "C" },
  ];
  assert.equal(shortestPath(edges, "A", "C"), 1);
  assert.equal(shortestPath(edges, "A", "B"), 1);
});

test("returns -1 when there is no path", () => {
  const edges = [
    { from: "A", to: "B" },
    { from: "B", to: "C" },
  ];
  assert.equal(shortestPath(edges, "A", "D"), -1);
  assert.equal(shortestPath(edges, "C", "A"), -1);
  assert.equal(shortestPath([], "A", "B"), -1);
});

test("follows edge direction", () => {
  assert.equal(shortestPath([{ from: "B", to: "A" }], "A", "B"), -1);
  assert.equal(shortestPath([{ from: "B", to: "A" }], "B", "A"), 1);
});

test("handles cycles, self-loops, and duplicate edges", () => {
  const edges = [
    { from: "A", to: "B" },
    { from: "B", to: "C" },
    { from: "C", to: "A" },
    { from: "A", to: "B" },
    { from: "B", to: "B" },
  ];
  assert.equal(shortestPath(edges, "A", "C"), 2);
  assert.equal(shortestPath(edges, "C", "B"), 2);
  assert.equal(shortestPath(edges, "B", "A"), 2);
});

test("picks the shortest branch in a wider graph", () => {
  const edges = [
    { from: "S", to: "A" },
    { from: "A", to: "B" },
    { from: "B", to: "T" },
    { from: "S", to: "C" },
    { from: "C", to: "T" },
    { from: "C", to: "D" },
    { from: "D", to: "T" },
  ];
  assert.equal(shortestPath(edges, "S", "T"), 2);
  assert.equal(shortestPath(edges, "A", "T"), 2);
  assert.equal(shortestPath(edges, "S", "D"), 2);
});
