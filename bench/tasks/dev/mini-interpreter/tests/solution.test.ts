import { test } from "node:test";
import assert from "node:assert/strict";
import { runProgram } from "../src/solution.ts";

test("runs a program with declarations, assignment, and prints", () => {
  const source = [
    "let a = 2",
    "let b = a * 3 + 1",
    "print b",
    "a = (0 - 7) / 2",
    "print a",
  ].join("\n");
  assert.deepEqual(runProgram(source), {
    ok: true,
    output: ["7", "-3"],
    vars: { a: -3, b: 7 },
  });
});

test("evaluates precedence, unary minus, and parentheses", () => {
  const source = [
    "print 1 + 2 * 3",
    "print 10 - 2 - 3",
    "print 8 / 4 / 2",
    "print -2 * 3",
    "print 2 * -3",
    "print -(-5)",
    "print -(2 + 3)",
    "print 7 / 2",
    "print (0 - 8) / 3",
  ].join("\n");
  assert.deepEqual(runProgram(source), {
    ok: true,
    output: ["7", "5", "1", "-6", "-6", "5", "-5", "3", "-2"],
    vars: {},
  });
});

test("ignores comments and blank lines but counts them in line numbers", () => {
  const okSource = ["# header", "", "let x = 1 # inline", "   # another", "print x"].join("\n");
  assert.deepEqual(runProgram(okSource), { ok: true, output: ["1"], vars: { x: 1 } });
  const badSource = ["let x = 1", "# comment", "", "print missing"].join("\n");
  assert.deepEqual(runProgram(badSource), {
    ok: false,
    error: "unknown variable",
    line: 4,
    output: [],
    vars: { x: 1 },
  });
});

test("keeps state before a failing statement", () => {
  const source = [
    "print 1",
    "let a = 10",
    "print a",
    "let b = a / (a - 10)",
    "print b",
  ].join("\n");
  assert.deepEqual(runProgram(source), {
    ok: false,
    error: "division by zero",
    line: 4,
    output: ["1", "10"],
    vars: { a: 10 },
  });
  const assign = ["let a = 10", "print a", "a = a / 0", "print a"].join("\n");
  assert.deepEqual(runProgram(assign), {
    ok: false,
    error: "division by zero",
    line: 3,
    output: ["10"],
    vars: { a: 10 },
  });
});

test("rejects duplicate declarations", () => {
  const source = ["let x = 1", "print x", "let x = 2", "print x"].join("\n");
  assert.deepEqual(runProgram(source), {
    ok: false,
    error: "duplicate variable",
    line: 3,
    output: ["1"],
    vars: { x: 1 },
  });
});

test("rejects unknown names", () => {
  assert.deepEqual(runProgram("print y"), {
    ok: false,
    error: "unknown variable",
    line: 1,
    output: [],
    vars: {},
  });
  assert.deepEqual(runProgram("y = 1"), {
    ok: false,
    error: "unknown variable",
    line: 1,
    output: [],
    vars: {},
  });
  assert.deepEqual(runProgram(["let a = 1", "print a + b"].join("\n")), {
    ok: false,
    error: "unknown variable",
    line: 2,
    output: [],
    vars: { a: 1 },
  });
});

test("rejects syntax errors", () => {
  const bad = [
    "let = 1",
    "let x =",
    "let x 1",
    "x",
    "print",
    "print 1 2",
    "let print = 1",
    "let let = 1",
    "let x = print + 1",
    "let x = 1.5",
    "print 1.5",
    "print 2(3)",
    "let 1x = 2",
    "let x = (1 + 2",
    "let x = 1)",
    "print 1 / / 2",
    "print 5 & 3",
    "Let x = 1",
    "PRINT 1",
    "x = ",
  ];
  for (const source of bad) {
    assert.deepEqual(
      runProgram(source),
      { ok: false, error: "syntax", line: 1, output: [], vars: {} },
      JSON.stringify(source),
    );
  }
  const multi = ["let a = 1", "print a", "print 2 3"].join("\n");
  assert.deepEqual(runProgram(multi), {
    ok: false,
    error: "syntax",
    line: 3,
    output: ["1"],
    vars: { a: 1 },
  });
});

test("supports underscores, digits, and names starting with a keyword", () => {
  const source = ["let _a1 = 2", "let printx = 3", "print _a1 + printx"].join("\n");
  assert.deepEqual(runProgram(source), {
    ok: true,
    output: ["5"],
    vars: { _a1: 2, printx: 3 },
  });
});

test("allows tight spacing around equals and operators", () => {
  const source = ["let x=1+2", "x=x*2", "print x"].join("\n");
  assert.deepEqual(runProgram(source), { ok: true, output: ["6"], vars: { x: 6 } });
});

test("accepts empty programs", () => {
  assert.deepEqual(runProgram(""), { ok: true, output: [], vars: {} });
  assert.deepEqual(runProgram("# only a comment\n\n   \n"), { ok: true, output: [], vars: {} });
});
