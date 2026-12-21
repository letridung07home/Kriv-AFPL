import { test } from "node:test";
import assert from "node:assert/strict";
import { evalExpr } from "../src/solution.ts";

function value(input: string): number {
  const result = evalExpr(input);
  assert.equal(result.ok, true, `expected ${JSON.stringify(input)} to be valid, got ${JSON.stringify(result)}`);
  if (!result.ok) throw new Error("unreachable");
  return result.value;
}

test("respects operator precedence", () => {
  assert.equal(value("1 + 2 * 3"), 7);
  assert.equal(value("2 * 3 + 4 * 5"), 26);
  assert.equal(value("10 - 2 - 3"), 5);
  assert.equal(value("8 / 4 / 2"), 1);
  assert.equal(value("1 + 2 * (3 + 4)"), 15);
});

test("evaluates parentheses and whitespace", () => {
  assert.equal(value("(1 + 2) * 3"), 9);
  assert.equal(value("  ( 1 + 2 ) * 3  "), 9);
  assert.equal(value("((2 + 3) * (4 - 1)) / 5"), 3);
  assert.equal(value("(42)"), 42);
  assert.equal(value("42"), 42);
});

test("truncates division toward zero", () => {
  assert.equal(value("7 / 2"), 3);
  assert.equal(value("(0 - 7) / 2"), -3);
  assert.equal(value("(0 - 8) / 3"), -2);
  assert.equal(value("(0 - 5) * (0 - 4) / 2"), 10);
});

test("reports division by zero", () => {
  assert.deepEqual(evalExpr("1 / 0"), { ok: false, error: "division by zero" });
  assert.deepEqual(evalExpr("1 / (2 - 2)"), { ok: false, error: "division by zero" });
  assert.deepEqual(evalExpr("0 * (1 / 0)"), { ok: false, error: "division by zero" });
});

test("rejects syntax errors", () => {
  const bad = [
    "",
    "   ",
    "1 +",
    "* 2",
    "2(3)",
    "(1 + 2",
    "1 + 2)",
    "1 2",
    "-5",
    "1 * -2",
    "1 / / 2",
    "1 + (2 * )",
    "1.5 + 1",
    "a + 1",
    "5 & 3",
    "()",
  ];
  for (const input of bad) {
    assert.deepEqual(
      evalExpr(input),
      { ok: false, error: "syntax" },
      `expected syntax error for ${JSON.stringify(input)}`,
    );
  }
});

test("checks syntax before division by zero", () => {
  assert.deepEqual(evalExpr("1 / 0 + ("), { ok: false, error: "syntax" });
  assert.deepEqual(evalExpr("1 / 0 )"), { ok: false, error: "syntax" });
});
