import { test } from "node:test";
import assert from "node:assert/strict";
import { validateUser } from "../src/solution.ts";

test("accepts a valid record", () => {
  assert.deepEqual(
    validateUser({ name: "Ada Lovelace", email: "ada@example.com", age: 36 }),
    [],
  );
  assert.deepEqual(validateUser({ name: "Bo", email: "a.b+c@sub.example.org", age: 0 }), []);
  assert.deepEqual(validateUser({ name: "X", email: "x@y.co", age: 150 }), []);
});

test("validates the name", () => {
  const valid = { email: "a@b.co", age: 20 };
  assert.deepEqual(validateUser({ ...valid, name: "" }), ["name:invalid"]);
  assert.deepEqual(validateUser({ ...valid, name: "   " }), ["name:invalid"]);
  assert.deepEqual(validateUser({ ...valid, name: 42 }), ["name:invalid"]);
  assert.deepEqual(validateUser({ ...valid, name: null }), ["name:invalid"]);
  assert.deepEqual(validateUser({ ...valid, name: "x".repeat(51) }), ["name:invalid"]);
  assert.deepEqual(validateUser({ ...valid, name: "x".repeat(50) }), []);
  assert.deepEqual(validateUser({ ...valid, name: "  Ada  " }), []);
});

test("validates the email", () => {
  const valid = { name: "Ada", age: 20 };
  const badEmails: unknown[] = [
    "",
    "bad",
    "ada@",
    "@example.com",
    "ada@example",
    "a@@b.co",
    "a@b..co",
    "a@.com",
    "a@b.",
    "a b@c.co",
    " ada@b.co",
    5,
    null,
  ];
  for (const email of badEmails) {
    assert.deepEqual(
      validateUser({ ...valid, email }),
      ["email:invalid"],
      `expected email to be rejected: ${String(email)}`,
    );
  }
  assert.deepEqual(validateUser({ ...valid, email: "x@y.co" }), []);
});

test("validates the age", () => {
  const valid = { name: "Ada", email: "ada@example.com" };
  const badAges: unknown[] = [-1, 151, 36.5, "36", null, undefined, Number.NaN, Infinity];
  for (const age of badAges) {
    assert.deepEqual(
      validateUser({ ...valid, age }),
      ["age:invalid"],
      `expected age to be rejected: ${String(age)}`,
    );
  }
  assert.deepEqual(validateUser({ ...valid, age: 0 }), []);
  assert.deepEqual(validateUser({ ...valid, age: 150 }), []);
});

test("returns errors in name, email, age order", () => {
  assert.deepEqual(validateUser({ name: "", email: "bad", age: -1 }), [
    "name:invalid",
    "email:invalid",
    "age:invalid",
  ]);
  assert.deepEqual(validateUser({ name: 12, email: null, age: undefined }), [
    "name:invalid",
    "email:invalid",
    "age:invalid",
  ]);
  assert.deepEqual(validateUser({ name: "Ada", email: "bad", age: 200 }), [
    "email:invalid",
    "age:invalid",
  ]);
});
