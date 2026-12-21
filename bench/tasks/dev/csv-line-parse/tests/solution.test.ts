import { test } from "node:test";
import assert from "node:assert/strict";
import { parseCsvLine } from "../src/solution.ts";

test("splits unquoted fields", () => {
  assert.deepEqual(parseCsvLine("a,b,c"), ["a", "b", "c"]);
});

test("keeps commas inside quotes", () => {
  assert.deepEqual(parseCsvLine('"a,b",c'), ["a,b", "c"]);
});

test("turns doubled quotes into one quote", () => {
  assert.deepEqual(parseCsvLine('"say ""hi""",x'), ['say "hi"', "x"]);
});

test("handles an empty line and empty fields", () => {
  assert.deepEqual(parseCsvLine(""), [""]);
  assert.deepEqual(parseCsvLine("a,"), ["a", ""]);
  assert.deepEqual(parseCsvLine(",a"), ["", "a"]);
  assert.deepEqual(parseCsvLine(","), ["", ""]);
});

test("keeps spaces in fields", () => {
  assert.deepEqual(parseCsvLine('a ," b "'), ["a ", " b "]);
});

test("reads a quoted field at the end of the line", () => {
  assert.deepEqual(parseCsvLine('a,"b"'), ["a", "b"]);
  assert.deepEqual(parseCsvLine('"",a'), ["", "a"]);
});

test("rejects an unclosed quote", () => {
  assert.throws(() => parseCsvLine('"abc'), Error);
  assert.throws(() => parseCsvLine('a,"b""'), Error);
});

test("rejects text after a closing quote", () => {
  assert.throws(() => parseCsvLine('"a"x,b'), Error);
  assert.throws(() => parseCsvLine('"a" "b"'), Error);
});
