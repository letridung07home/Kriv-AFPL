import { test } from "node:test";
import assert from "node:assert/strict";
import { compareHands } from "../src/solution.ts";

test("ranks categories from straight flush down", () => {
  const royal = ["As", "Ks", "Qs", "Js", "Ts", "2c", "3d"];
  const quads = ["9h", "9d", "9s", "9c", "Ac", "Kd", "2s"];
  assert.equal(compareHands(royal, quads), 1);
  assert.equal(compareHands(quads, royal), -1);
  const lowStraightFlush = ["2h", "3h", "4h", "5h", "6h", "Ad", "Kd"];
  const quadAces = ["Ah", "As", "Ad", "Ac", "Kh", "Qd", "2c"];
  assert.equal(compareHands(lowStraightFlush, quadAces), 1);
});

test("compares straights and handles the wheel", () => {
  const wheel = ["As", "2d", "3c", "4h", "5s", "9c", "9d"];
  const sixHigh = ["2s", "3d", "4c", "5h", "6s", "Kc", "Qd"];
  assert.equal(compareHands(wheel, sixHigh), -1);
  const broadway = ["Ts", "Jd", "Qc", "Kh", "As", "2d", "3h"];
  assert.equal(compareHands(broadway, sixHigh), 1);
  const less = ["2s", "3d", "4c", "5h", "6s", "Kc", "Qd"];
  const more = ["3s", "4d", "5c", "6h", "7s", "Kc", "Qd"];
  assert.equal(compareHands(less, more), -1);
});

test("compares straight flushes when more than five suited cards exist", () => {
  const nineHigh = ["9h", "8h", "7h", "6h", "5h", "4h", "2c"];
  const tenHigh = ["Th", "9h", "8h", "7h", "6h", "5h", "2c"];
  assert.equal(compareHands(nineHigh, tenHigh), -1);
  assert.equal(compareHands(tenHigh, nineHigh), 1);
  const wheelFlush = ["Ah", "2h", "3h", "4h", "5h", "Kc", "Qd"];
  const sixFlush = ["2s", "3s", "4s", "5s", "6s", "Ac", "Kd"];
  assert.equal(compareHands(wheelFlush, sixFlush), -1);
});

test("compares full houses, including hands with two trips", () => {
  const kingsQueens = ["Kh", "Kd", "Ks", "Qh", "Qd", "Qs", "2c"];
  const acesTwos = ["Ah", "Ad", "Ac", "2h", "2d", "3s", "4c"];
  assert.equal(compareHands(kingsQueens, acesTwos), -1);
  assert.equal(compareHands(kingsQueens, kingsQueens), 0);
  const queensJacks = ["Qh", "Qd", "Qs", "Jh", "Jd", "Jc", "2c"];
  assert.equal(compareHands(kingsQueens, queensJacks), 1);
});

test("compares flushes by descending ranks", () => {
  const a = ["Ah", "Qh", "9h", "5h", "2h", "3c", "4d"];
  const b = ["As", "Qs", "Js", "5s", "2s", "3d", "4c"];
  assert.equal(compareHands(a, b), -1);
  assert.equal(compareHands(b, a), 1);
});

test("orders flush above straight and full house above flush", () => {
  const flush = ["Ah", "Kh", "9h", "5h", "2h", "3c", "4d"];
  const straight = ["Ts", "Jd", "Qc", "Kh", "As", "2c", "3s"];
  assert.equal(compareHands(flush, straight), 1);
  const fullHouse = ["Kh", "Kd", "Ks", "Qh", "Qd", "Qs", "2c"];
  assert.equal(compareHands(fullHouse, flush), 1);
});

test("compares two pair and three pairs by kicker", () => {
  const a = ["Ah", "Ad", "Kc", "Ks", "Qd", "2c", "3s"];
  const b = ["Ac", "As", "Kh", "Kd", "Jd", "2d", "3h"];
  assert.equal(compareHands(a, b), 1);
  const threePairsA = ["As", "Ad", "Ks", "Kd", "Qs", "Qd", "2c"];
  const threePairsB = ["Ah", "Ad", "Ks", "Kd", "Js", "Jd", "3c"];
  assert.equal(compareHands(threePairsA, threePairsB), 1);
});

test("compares pairs and high cards by kickers", () => {
  const pairA = ["9s", "9d", "Ah", "Kd", "Qc", "2s", "3h"];
  const pairB = ["9h", "9c", "As", "Kc", "Jd", "2h", "3s"];
  assert.equal(compareHands(pairA, pairB), 1);
  const highA = ["As", "Kd", "Qh", "9c", "7s", "2d", "3h"];
  const highB = ["Ah", "Ks", "Qd", "8c", "7h", "2s", "4d"];
  assert.equal(compareHands(highA, highB), 1);
  assert.equal(compareHands(highB, highA), -1);
});

test("detects ties and ignores suits", () => {
  assert.equal(
    compareHands(
      ["As", "Kd", "Qh", "Jc", "Ts", "2c", "3d"],
      ["Ah", "Ks", "Qd", "Jh", "Tc", "4c", "5d"],
    ),
    0,
  );
  assert.equal(
    compareHands(
      ["Ah", "Kh", "Qh", "Jh", "9h", "Ts", "2c"],
      ["As", "Ks", "Qs", "Js", "9s", "Td", "2d"],
    ),
    0,
  );
});

test("rejects invalid hands", () => {
  const valid = ["As", "Kd", "Qh", "Jc", "Ts", "2c", "3d"];
  const bad = [
    ["As", "Kd", "Qh", "Jc", "Ts", "2c"],
    ["As", "Kd", "Qh", "Jc", "Ts", "2c", "3d", "4h"],
    ["As", "As", "Qh", "Jc", "Ts", "2c", "3d"],
    ["1s", "Kd", "Qh", "Jc", "Ts", "2c", "3d"],
    ["As", "Kd", "Qh", "Jc", "Ts", "2c", "3x"],
    ["as", "Kd", "Qh", "Jc", "Ts", "2c", "3d"],
    ["As", "Kd", "Qh", "Jc", "Ts", "2c", "10d"],
  ];
  for (const hand of bad) {
    assert.throws(() => compareHands(hand, valid), { message: "invalid hand" }, JSON.stringify(hand));
    assert.throws(() => compareHands(valid, hand), { message: "invalid hand" }, JSON.stringify(hand));
  }
  assert.equal(compareHands(valid, [...valid]), 0);
});
