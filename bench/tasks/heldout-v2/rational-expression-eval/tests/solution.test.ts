import { test } from "node:test";
import assert from "node:assert/strict";
import { evaluateRational } from "../src/solution.ts";

function invalid(expression: string): void {
  assert.throws(
    () => evaluateRational(expression),
    { message: "invalid expression" },
    `expected invalid expression for ${JSON.stringify(expression)}`,
  );
}

function zero(expression: string): void {
  assert.throws(
    () => evaluateRational(expression),
    { message: "division by zero" },
    `expected division by zero for ${JSON.stringify(expression)}`,
  );
}

test("evaluates the documented examples", () => {
  assert.equal(evaluateRational("1/2 + 1/3"), "5/6");
  assert.equal(evaluateRational("2/4"), "1/2");
  assert.equal(evaluateRational("1 - 1/2"), "1/2");
  assert.equal(evaluateRational("(1/2) / (3/4)"), "2/3");
  assert.equal(evaluateRational("-2/4"), "-1/2");
  assert.equal(evaluateRational("2 * 3"), "6");
});

test("respects precedence and left associativity", () => {
  assert.equal(evaluateRational("1 + 2 * 3"), "7");
  assert.equal(evaluateRational("1/2 + 1/3 * 3/4"), "3/4");
  assert.equal(evaluateRational("10 - 3 - 2"), "5");
  assert.equal(evaluateRational("8 / 4 / 2"), "1");
  assert.equal(evaluateRational("1/2 * 2/3"), "1/3");
  assert.equal(evaluateRational("1/2 / 3 / 4"), "1/24");
  assert.equal(evaluateRational("1 + 2 * (3 + 4)"), "15");
  assert.equal(evaluateRational("2 * 3 + 4 * 5"), "26");
});

test("evaluates parentheses and whitespace", () => {
  assert.equal(evaluateRational("(1 + 2) * 3"), "9");
  assert.equal(evaluateRational("  ( 1 / 2 ) * ( 2 / 3 )  "), "1/3");
  assert.equal(evaluateRational("((2 + 3) * (4 - 1)) / 5"), "3");
  assert.equal(evaluateRational("(42)"), "42");
  assert.equal(evaluateRational("42"), "42");
  assert.equal(evaluateRational("((1))"), "1");
  assert.equal(evaluateRational("\t1\t/\t2\t"), "1/2");
  assert.equal(evaluateRational("1 / (2)"), "1/2");
  assert.equal(evaluateRational("(1/2 + 1/3) / (1/4 - 1/5)"), "50/3");
});

test("handles unary minus chains", () => {
  assert.equal(evaluateRational("-2 * 3"), "-6");
  assert.equal(evaluateRational("2 * -3"), "-6");
  assert.equal(evaluateRational("-2/-4"), "1/2");
  assert.equal(evaluateRational("--4"), "4");
  assert.equal(evaluateRational("---1/2"), "-1/2");
  assert.equal(evaluateRational("-(2 + 3)"), "-5");
  assert.equal(evaluateRational("- (1/2 + 1/3)"), "-5/6");
  assert.equal(evaluateRational("2 - -3"), "5");
  assert.equal(evaluateRational("2--3"), "5");
  assert.equal(evaluateRational("2/-4"), "-1/2");
  assert.equal(evaluateRational("- 1 / 2"), "-1/2");
  assert.equal(evaluateRational("-(1/2) * -(2/3)"), "1/3");
});

test("reduces to lowest terms with positive denominators", () => {
  assert.equal(evaluateRational("2/4"), "1/2");
  assert.equal(evaluateRational("-2/4"), "-1/2");
  assert.equal(evaluateRational("2/-4"), "-1/2");
  assert.equal(evaluateRational("-2/-4"), "1/2");
  assert.equal(evaluateRational("6/8 + 1/8"), "7/8");
  assert.equal(evaluateRational("7/2 - 5/2"), "1");
  assert.equal(evaluateRational("5/5"), "1");
  assert.equal(evaluateRational("001/003"), "1/3");
  assert.equal(evaluateRational("007"), "7");
  assert.equal(evaluateRational("0/5"), "0");
  assert.equal(evaluateRational("-0"), "0");
  assert.equal(evaluateRational("0 / -5"), "0");
  assert.equal(evaluateRational("0 * -3"), "0");
  assert.equal(evaluateRational("-4/8 + 1/4"), "-1/4");
  assert.equal(evaluateRational("1000000/3 * 3/1000000"), "1");
});

test("computes exact nested fractions", () => {
  assert.equal(evaluateRational("(1/2 + 1/3) / (1/4 - 1/5)"), "50/3");
  assert.equal(evaluateRational("1/2 + 1/4 + 1/8 + 1/16"), "15/16");
  assert.equal(evaluateRational("((1/3) * (3/7)) / (2/7)"), "1/2");
  assert.equal(evaluateRational("1/2 + (3/4 - 1/4) * 2"), "3/2");
  assert.equal(evaluateRational("((2 + 1) / 3) / ((4 - 1) / 9)"), "3");
  assert.equal(evaluateRational("-(1/2 - 3/4) / (2 - 1/3)"), "3/20");
  assert.equal(evaluateRational("(1/2 + 1/3) * (3/5 - 1/2)"), "1/12");
});

test("reports division by zero", () => {
  zero("1/0");
  zero("1/(2-2)");
  zero("0*(1/0)");
  zero("(1/2)/(1/3 - 1/3)");
  zero("0/0");
  zero("-1/0");
  zero("1 / -0");
});

test("checks syntax before division by zero", () => {
  invalid("1/0 + (");
  invalid("1/0 )");
  invalid("1/0 + * 2");
  invalid("1/0 2");
  invalid("(1/0");
});

test("rejects empty input and unknown characters", () => {
  invalid("");
  invalid("   ");
  invalid("\t");
  invalid("\t \t");
  invalid("a+1");
  invalid("1.5+1");
  invalid("2^3");
  invalid("1\n+2");
  invalid("1;2");
  invalid("1,2");
  invalid("1 + 2 # comment");
  invalid("$1");
});

test("rejects malformed expressions", () => {
  invalid("+1");
  invalid("1 + +1");
  invalid("-");
  invalid("+");
  invalid("*");
  invalid("/");
  invalid("1 +");
  invalid("1 -");
  invalid("* 2");
  invalid("2(3)");
  invalid("(1 + 2");
  invalid("1 + 2)");
  invalid("1 2");
  invalid("1 / / 2");
  invalid("()");
  invalid("1 + (2 * )");
  invalid("1 ** 2");
  invalid("1..2");
  invalid("1 + -");
  invalid("2 ^ 3");
  invalid("(1 + 2))");
  invalid("((1 + 2)");
});
