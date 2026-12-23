import { test } from "node:test";
import assert from "node:assert/strict";
import { evaluateRoman } from "../src/solution.ts";

test("adds canonical Roman numerals", () => {
  assert.equal(evaluateRoman("I + I"), "II");
  assert.equal(evaluateRoman("IV + VI"), "X");
  assert.equal(evaluateRoman("XLV + LV"), "C");
  assert.equal(evaluateRoman("CMXCIX + I"), "M");
  assert.equal(evaluateRoman("M + M"), "MM");
  assert.equal(evaluateRoman("DCCC + C"), "CM");
});

test("subtracts and multiplies canonical Roman numerals", () => {
  assert.equal(evaluateRoman("X - I"), "IX");
  assert.equal(evaluateRoman("C - XL"), "LX");
  assert.equal(evaluateRoman("MM - DCCC"), "MCC");
  assert.equal(evaluateRoman("MCMXCIV - I"), "MCMXCIII");
  assert.equal(evaluateRoman("VI * VII"), "XLII");
  assert.equal(evaluateRoman("XL * L"), "MM");
  assert.equal(evaluateRoman("I * MMMCMXCIX"), "MMMCMXCIX");
});

test("divides with truncation toward zero", () => {
  assert.equal(evaluateRoman("X / III"), "III");
  assert.equal(evaluateRoman("V / II"), "II");
  assert.equal(evaluateRoman("C / X"), "X");
  assert.equal(evaluateRoman("MMM / II"), "MD");
  assert.equal(evaluateRoman("IV / II"), "II");
  assert.equal(evaluateRoman("I / I"), "I");
});

test("ignores spaces and tabs between tokens", () => {
  assert.equal(evaluateRoman("IV+VI"), "X");
  assert.equal(evaluateRoman("  XLV   *  II  "), "XC");
  assert.equal(evaluateRoman("\tC-\tI"), "XCIX");
  assert.equal(evaluateRoman("M/I"), "M");
  assert.equal(evaluateRoman(" XL\t+\tXL "), "LXXX");
});

test("handles boundary results from 1 to 3999", () => {
  assert.equal(evaluateRoman("I + I"), "II");
  assert.equal(evaluateRoman("MMMCMXCIX - MMMCMXCVIII"), "I");
  assert.equal(evaluateRoman("I + MMMCMXCVIII"), "MMMCMXCIX");
  assert.equal(evaluateRoman("MMMCMXCIX / I"), "MMMCMXCIX");
  assert.equal(evaluateRoman("I * I"), "I");
});

test("rejects non-canonical and malformed numerals", () => {
  const badNumerals = [
    "IIII",
    "VX",
    "IC",
    "XXXX",
    "LL",
    "VV",
    "DD",
    "MCMC",
    "MMMM",
    "iv",
    "ABC",
    "I!",
  ];
  for (const numeral of badNumerals) {
    assert.throws(() => evaluateRoman(numeral + " + I"), { message: "invalid numeral" }, numeral);
    assert.throws(() => evaluateRoman("I + " + numeral), { message: "invalid numeral" }, numeral);
  }
  assert.throws(() => evaluateRoman("IIII + VX"), { message: "invalid numeral" });
  assert.throws(() => evaluateRoman("abc + IIII"), { message: "invalid numeral" });
});

test("rejects results outside 1 to 3999", () => {
  assert.throws(() => evaluateRoman("MMMCMXCIX + I"), { message: "out of range" });
  assert.throws(() => evaluateRoman("I - I"), { message: "out of range" });
  assert.throws(() => evaluateRoman("I - II"), { message: "out of range" });
  assert.throws(() => evaluateRoman("I / V"), { message: "out of range" });
  assert.throws(() => evaluateRoman("II / V"), { message: "out of range" });
  assert.throws(() => evaluateRoman("MMMCMXCIX * II"), { message: "out of range" });
  assert.throws(() => evaluateRoman("M * M"), { message: "out of range" });
  assert.throws(() => evaluateRoman("N + N"), { message: "out of range" });
  assert.throws(() => evaluateRoman("N * V"), { message: "out of range" });
});

test("handles zero input and rejects division by zero", () => {
  assert.equal(evaluateRoman("N + I"), "I");
  assert.equal(evaluateRoman("I + N"), "I");
  assert.equal(evaluateRoman("V - N"), "V");
  assert.equal(evaluateRoman("N + V"), "V");
  assert.throws(() => evaluateRoman("V / N"), { message: "division by zero" });
  assert.throws(() => evaluateRoman("N / N"), { message: "division by zero" });
  assert.throws(() => evaluateRoman("N / V"), { message: "out of range" });
  assert.throws(() => evaluateRoman("N - I"), { message: "out of range" });
});

test("checks token shape before numeral validity", () => {
  const badExpressions = ["", "   ", "X", "X +", "+ X", "X + I + V", "X ++ I", "V + -", "X Y + I", "abc +"];
  for (const expr of badExpressions) {
    assert.throws(() => evaluateRoman(expr), { message: "invalid expression" }, JSON.stringify(expr));
  }
  assert.throws(() => evaluateRoman("X + I!"), { message: "invalid numeral" });
  assert.throws(() => evaluateRoman("V\n+ I"), { message: "invalid numeral" });
  assert.throws(() => evaluateRoman("abc + IIII"), { message: "invalid numeral" });
});
