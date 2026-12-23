import { test } from "node:test";
import assert from "node:assert/strict";
import { validateSchema } from "../src/solution.ts";

test("accepts values that match simple object schemas", () => {
  const schema = {
    type: "object",
    required: ["name"],
    properties: {
      name: { type: "string", minLength: 1 },
      age: { type: "integer", minimum: 0 },
    },
  };
  assert.deepEqual(validateSchema(schema, { name: "Ada", age: 36 }), []);
  assert.deepEqual(validateSchema(schema, { name: "Ada" }), []);
  assert.deepEqual(validateSchema(schema, { name: "Ada", extra: true }), []);
});

test("reports root type, enum, and bound errors", () => {
  const colorSchema = { type: "string", enum: ["red", "green"] };
  assert.deepEqual(validateSchema(colorSchema, 5), ["expected string", "enum mismatch"]);
  assert.deepEqual(validateSchema(colorSchema, "blue"), ["enum mismatch"]);
  assert.deepEqual(validateSchema(colorSchema, "red"), []);

  const sizeSchema = { type: ["integer", "null"], minimum: 10, maximum: 20 };
  assert.deepEqual(validateSchema(sizeSchema, null), []);
  assert.deepEqual(validateSchema(sizeSchema, 15), []);
  assert.deepEqual(validateSchema(sizeSchema, 5), ["below minimum"]);
  assert.deepEqual(validateSchema(sizeSchema, 25), ["above maximum"]);
  assert.deepEqual(validateSchema(sizeSchema, "15"), ["expected integer or null"]);
  assert.deepEqual(validateSchema(sizeSchema, true), ["expected integer or null"]);
});

test("checks required, property bounds, and sorted additional properties", () => {
  const schema = {
    type: "object",
    required: ["b", "a"],
    minProperties: 2,
    maxProperties: 3,
    properties: {
      a: { type: "string" },
      b: { type: "integer" },
    },
    additionalProperties: false,
  };
  assert.deepEqual(validateSchema(schema, {}), [
    'missing required property "b"',
    'missing required property "a"',
    "too few properties",
  ]);
  assert.deepEqual(validateSchema(schema, { a: "x", b: 1, c: 2, d: 3 }), [
    "too many properties",
    '/c: additional property "c"',
    '/d: additional property "d"',
  ]);
  assert.deepEqual(validateSchema(schema, { a: 1, b: "x" }), [
    "/a: expected string",
    "/b: expected integer",
  ]);
  assert.deepEqual(validateSchema(schema, { a: "x", b: 1 }), []);
});

test("applies additionalProperties schemas to unknown keys", () => {
  const schema = {
    type: "object",
    properties: { id: { type: "string" } },
    additionalProperties: { type: "integer", minimum: 0 },
  };
  assert.deepEqual(validateSchema(schema, { id: "a", x: 1, y: -1, z: "no" }), [
    "/y: below minimum",
    "/z: expected integer",
  ]);
  assert.deepEqual(validateSchema(schema, { id: "a", extra: true }), [
    "/extra: expected integer",
  ]);
  const open = { type: "object", additionalProperties: true };
  assert.deepEqual(validateSchema(open, { a: [1, 2] }), []);
});

test("validates array bounds, uniqueness, and item schemas in index order", () => {
  const schema = {
    type: "array",
    minItems: 2,
    maxItems: 3,
    uniqueItems: true,
    items: { type: "integer", minimum: 1 },
  };
  assert.deepEqual(validateSchema(schema, []), ["too few items"]);
  assert.deepEqual(validateSchema(schema, [1, 1]), ["items not unique"]);
  assert.deepEqual(validateSchema(schema, [1, 2, 3, 4]), ["too many items"]);
  assert.deepEqual(validateSchema(schema, [1, 0, "x"]), [
    "/1: below minimum",
    "/2: expected integer",
  ]);
  assert.deepEqual(validateSchema(schema, [1, 2]), []);

  const unique = { type: "array", uniqueItems: true };
  assert.deepEqual(validateSchema(unique, [{ a: 1, b: 2 }, { b: 2, a: 1 }]), [
    "items not unique",
  ]);
  assert.deepEqual(validateSchema(unique, [[1, 2], [2, 1]]), []);
  assert.deepEqual(validateSchema(unique, [1, "1"]), []);
  assert.deepEqual(validateSchema(unique, [null, null]), ["items not unique"]);
});

test("checks string lengths by Unicode scalar and integer bounds", () => {
  const text = { type: "string", minLength: 2, maxLength: 4 };
  assert.deepEqual(validateSchema(text, "a"), ["string too short"]);
  assert.deepEqual(validateSchema(text, "abcde"), ["string too long"]);
  assert.deepEqual(validateSchema(text, "\u{1F600}"), ["string too short"]);
  assert.deepEqual(validateSchema(text, "\u{1F600}\u{1F600}"), []);
  assert.deepEqual(validateSchema(text, "abcd"), []);

  const number = { type: "integer", minimum: -2, maximum: 2 };
  assert.deepEqual(validateSchema(number, -3), ["below minimum"]);
  assert.deepEqual(validateSchema(number, -2), []);
  assert.deepEqual(validateSchema(number, 2), []);
});

test("validates every property schema and aggregates nested errors", () => {
  const schema = {
    type: "object",
    properties: {
      user: {
        type: "object",
        required: ["email"],
        properties: {
          email: { type: "string", minLength: 3 },
          tags: {
            type: "array",
            items: { type: "string", minLength: 2 },
            maxItems: 1,
          },
        },
      },
      list: {
        type: "array",
        items: {
          type: "object",
          required: ["id"],
          properties: { id: { type: "integer" } },
        },
      },
    },
  };
  const value = {
    user: { email: "a", tags: ["ok", "x"] },
    list: [{ id: 1 }, {}, { id: "bad" }],
  };
  assert.deepEqual(validateSchema(schema, value), [
    '/list/1: missing required property "id"',
    "/list/2/id: expected integer",
    "/user/email: string too short",
    "/user/tags: too many items",
    "/user/tags/1: string too short",
  ]);
});

test("reports minProperties and maxProperties with other object errors", () => {
  const schema = {
    type: "object",
    minProperties: 1,
    maxProperties: 1,
    required: ["k"],
  };
  assert.deepEqual(validateSchema(schema, {}), [
    'missing required property "k"',
    "too few properties",
  ]);
  assert.deepEqual(validateSchema(schema, { k: 1, m: 2 }), ["too many properties"]);
  assert.deepEqual(validateSchema({ type: "object", minProperties: 2 }, { a: 1 }), [
    "too few properties",
  ]);
});

test("ignores unknown keywords", () => {
  const schema = {
    type: "string",
    format: "email",
    title: "Name",
    pattern: "[",
    nullable: true,
    custom: { anything: [1, 2] },
  };
  assert.deepEqual(validateSchema(schema, "hello"), []);
  assert.deepEqual(validateSchema(schema, 5), ["expected string"]);
});

test("rejects malformed schemas before validating the value", () => {
  const badSchemas: unknown[] = [
    null,
    [],
    true,
    "string",
    { type: "float" },
    { type: [] },
    { type: ["string", "string"] },
    { type: ["string", 1] },
    { properties: [] },
    { properties: { a: [] } },
    { required: "a" },
    { required: [1] },
    { required: ["a", "a"] },
    { additionalProperties: "yes" },
    { additionalProperties: null },
    { items: true },
    { uniqueItems: "true" },
    { minItems: -1 },
    { maxItems: "3" },
    { minimum: "1" },
    { enum: "a" },
    { properties: { a: { items: { type: "bogus" } } } },
  ];
  for (const schema of badSchemas) {
    assert.throws(
      () => validateSchema(schema, "ok"),
      { message: "invalid schema" },
      JSON.stringify(schema),
    );
  }
  assert.deepEqual(validateSchema({ type: "integer", minimum: 0 }, 5), []);
});
