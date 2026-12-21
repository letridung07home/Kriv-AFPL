import { test } from "node:test";
import assert from "node:assert/strict";
import { isLegalMove } from "../src/solution.ts";
import type { Position } from "../src/solution.ts";

function pos(pieces: Record<string, string>): Position {
  return { pieces };
}

test("validates pawn pushes and double pushes", () => {
  assert.equal(isLegalMove(pos({ e2: "wP" }), "white", "e2-e3"), true);
  assert.equal(isLegalMove(pos({ e2: "wP" }), "white", "e2-e4"), true);
  assert.equal(isLegalMove(pos({ e2: "wP" }), "white", "e2-e5"), false);
  assert.equal(isLegalMove(pos({ e2: "wP" }), "white", "e2-e2"), false);
  assert.equal(isLegalMove(pos({ e2: "wP" }), "black", "e2-e3"), false);
  assert.equal(isLegalMove(pos({ d7: "bP" }), "black", "d7-d5"), true);
  assert.equal(isLegalMove(pos({ d7: "bP" }), "black", "d7-d6"), true);
  assert.equal(isLegalMove(pos({ d7: "bP" }), "black", "d7-d8"), false);
});

test("blocks pawn pushes and double pushes", () => {
  assert.equal(isLegalMove(pos({ e2: "wP", e3: "bN" }), "white", "e2-e4"), false);
  assert.equal(isLegalMove(pos({ e2: "wP", e4: "bN" }), "white", "e2-e4"), false);
  assert.equal(isLegalMove(pos({ e2: "wP", e3: "bN" }), "white", "e2-e3"), false);
  assert.equal(isLegalMove(pos({ e2: "wP", e5: "bP" }), "white", "e2-e4"), true);
});

test("handles pawn captures and diagonal restrictions", () => {
  const pieces = { e4: "wP", d5: "bR", e5: "bP" };
  assert.equal(isLegalMove(pos(pieces), "white", "e4-d5"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "e4-f5"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "e4-e5"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "e4-d4"), false);
  assert.equal(isLegalMove(pos({ e4: "wP", d5: "wN" }), "white", "e4-d5"), false);
  assert.equal(isLegalMove(pos({ e4: "wP", d5: "bR" }), "black", "e4-d5"), false);
});

test("requires promotion on the last rank", () => {
  assert.equal(isLegalMove(pos({ e7: "wP" }), "white", "e7-e8"), false);
  assert.equal(isLegalMove(pos({ e7: "wP" }), "white", "e7-e8=Q"), true);
  assert.equal(isLegalMove(pos({ e7: "wP" }), "white", "e7-e8=N"), true);
  assert.equal(isLegalMove(pos({ e7: "wP", e8: "bR" }), "white", "e7-e8=Q"), false);
  assert.equal(isLegalMove(pos({ a7: "wP", b8: "bR" }), "white", "a7-b8=Q"), true);
  assert.equal(isLegalMove(pos({ a7: "wP", b8: "bR" }), "white", "a7-b8"), false);
  assert.equal(isLegalMove(pos({ e2: "bP" }), "black", "e2-e1"), false);
  assert.equal(isLegalMove(pos({ e2: "bP" }), "black", "e2-e1=R"), true);
  assert.equal(isLegalMove(pos({ a1: "wR" }), "white", "a1-a2=Q"), false);
});

test("validates knight moves and jumps", () => {
  const pieces = { b1: "wN", b2: "wP", a3: "wP" };
  assert.equal(isLegalMove(pos(pieces), "white", "b1-c3"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "b1-d2"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "b1-a3"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "b1-b3"), false);
  assert.equal(isLegalMove(pos({ b1: "wN", c3: "bP" }), "white", "b1-c3"), true);
});

test("validates bishop moves and blocked diagonals", () => {
  assert.equal(isLegalMove(pos({ c1: "wB" }), "white", "c1-h6"), true);
  assert.equal(isLegalMove(pos({ c1: "wB" }), "white", "c1-b2"), true);
  assert.equal(isLegalMove(pos({ c1: "wB" }), "white", "c1-h5"), false);
  assert.equal(isLegalMove(pos({ c1: "wB", d2: "wP" }), "white", "c1-e3"), false);
  assert.equal(isLegalMove(pos({ c1: "wB", d2: "wP" }), "white", "c1-b2"), true);
});

test("validates rook moves and blocked lines", () => {
  const pieces = { a1: "wR", a3: "bP" };
  assert.equal(isLegalMove(pos(pieces), "white", "a1-a4"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "a1-a3"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "a1-b1"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "a1-b2"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "a1-a1"), false);
});

test("validates queen and king moves", () => {
  const pieces = { d4: "wQ", d6: "wP", e1: "wK", e2: "wP", f2: "bP" };
  assert.equal(isLegalMove(pos(pieces), "white", "d4-h8"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "d4-g7"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "d4-d7"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "d4-e6"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "d4-e4"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "e1-f1"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "e1-f2"), true);
  assert.equal(isLegalMove(pos(pieces), "white", "e1-e2"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "e1-e3"), false);
  assert.equal(isLegalMove(pos(pieces), "white", "e1-d2"), true);
});

test("ignores check rules", () => {
  const pieces = { e1: "wK", e2: "bR", e3: "bR" };
  assert.equal(isLegalMove(pos(pieces), "white", "e1-e2"), true);
  assert.equal(isLegalMove(pos({ e1: "wK", d2: "bQ" }), "white", "e1-d2"), true);
});

test("rejects malformed moves and positions", () => {
  const board = pos({ e2: "wP" });
  const badMoves = ["", "e2e4", "e9-e4", "e2-e9", "e2/e4", " e2-e4", "e2-e4 ", "e2-e4=x", "e2-e4=K", "e2-e4=Q=Q"];
  for (const move of badMoves) {
    assert.throws(() => isLegalMove(board, "white", move), { message: "invalid move" }, JSON.stringify(move));
  }
  const badPositions: Record<string, string>[] = [
    { z9: "wP" },
    { e2: "xP" },
    { e2: "wZ" },
    { e2: "P" },
    { e2: "wPP" },
    { e2: "" },
    { e0: "wK" },
  ];
  for (const pieces of badPositions) {
    assert.throws(
      () => isLegalMove(pos(pieces), "white", "e2-e4"),
      { message: "invalid position" },
      JSON.stringify(pieces),
    );
  }
});
