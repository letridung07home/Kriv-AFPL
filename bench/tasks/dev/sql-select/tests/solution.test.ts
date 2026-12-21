import { test } from "node:test";
import assert from "node:assert/strict";
import { query } from "../src/solution.ts";
import type { Row } from "../src/solution.ts";

const people: Row[] = [
  { name: "Ada", age: 36, city: "London", score: 10 },
  { name: "Bo", age: 25, city: "Paris", score: 7 },
  { name: "Cy", age: 36, city: "New York", score: -2 },
  { name: "Di", age: 40, city: "Paris", score: 7 },
];

test("selects all columns and specific columns in order", () => {
  assert.deepEqual(query(people, "select * from t"), people);
  const projected = query(people, "SELECT name, age FROM t");
  assert.deepEqual(projected, [
    { name: "Ada", age: 36 },
    { name: "Bo", age: 25 },
    { name: "Cy", age: 36 },
    { name: "Di", age: 40 },
  ]);
  assert.deepEqual(Object.keys(projected[0]), ["name", "age"]);
  assert.notEqual(projected[0], people[0]);
});

test("filters with comparisons and AND", () => {
  assert.deepEqual(query(people, "SELECT name FROM t WHERE age >= 30 AND city = 'Paris'"), [
    { name: "Di" },
  ]);
  assert.deepEqual(query(people, "SELECT name FROM t WHERE score < 7"), [{ name: "Cy" }]);
  assert.deepEqual(query(people, "SELECT name FROM t WHERE city != 'Paris'"), [
    { name: "Ada" },
    { name: "Cy" },
  ]);
  assert.deepEqual(query(people, "SELECT name FROM t WHERE age = 36"), [
    { name: "Ada" },
    { name: "Cy" },
  ]);
  assert.deepEqual(query(people, "SELECT name FROM t WHERE score <= 7 AND age > 30"), [
    { name: "Cy" },
    { name: "Di" },
  ]);
  assert.deepEqual(query(people, "SELECT name FROM t WHERE age > 99"), []);
});

test("handles mixed keyword case and strings with spaces", () => {
  assert.deepEqual(query(people, "select name from t where city = 'New York'"), [
    { name: "Cy" },
  ]);
  assert.deepEqual(
    query(people, "SeLeCt name FrOm t WhErE age = 36 AnD city = 'London'"),
    [{ name: "Ada" }],
  );
});

test("uses strict type rules in comparisons", () => {
  const rows: Row[] = [{ v: 1 }, { v: "1" }, { v: null }, {}];
  assert.deepEqual(query(rows, "SELECT v FROM t WHERE v = 1"), [{ v: 1 }]);
  assert.deepEqual(query(rows, "SELECT v FROM t WHERE v != 1"), [{ v: "1" }]);
  assert.deepEqual(query(rows, "SELECT v FROM t WHERE v >= 1"), [{ v: 1 }]);
  assert.deepEqual(query(rows, "SELECT v FROM t WHERE v = '1'"), [{ v: "1" }]);
  assert.deepEqual(query(rows, "SELECT v FROM t WHERE v < '2'"), [{ v: "1" }]);
  assert.deepEqual(query(rows, "SELECT v FROM t WHERE v != '1'"), [{ v: 1 }]);
});

test("treats missing columns as null and expands star over all input columns", () => {
  const rows: Row[] = [{ a: 1 }, { b: 2 }];
  const starred = query(rows, "SELECT * FROM t");
  assert.deepEqual(starred, [
    { a: 1, b: null },
    { a: null, b: 2 },
  ]);
  assert.deepEqual(Object.keys(starred[0]), ["a", "b"]);
  assert.deepEqual(query(rows, "SELECT a FROM t"), [{ a: 1 }, { a: null }]);
  assert.deepEqual(query(rows, "SELECT a FROM t WHERE a = 1"), [{ a: 1 }]);
  assert.deepEqual(query(rows, "SELECT a FROM t ORDER BY a ASC"), [{ a: null }, { a: 1 }]);
});

test("orders by multiple keys with nulls and stable ties", () => {
  const rows: Row[] = [
    { name: "a", g: 2, s: 10 },
    { name: "b", g: 1, s: 20 },
    { name: "c", g: 2, s: 5 },
    { name: "d", g: 2, s: 10 },
    { name: "e", g: null, s: 1 },
  ];
  assert.deepEqual(query(rows, "SELECT name FROM t ORDER BY g DESC, s ASC"), [
    { name: "c" },
    { name: "a" },
    { name: "d" },
    { name: "b" },
    { name: "e" },
  ]);
  assert.deepEqual(query(rows, "SELECT name FROM t ORDER BY g ASC, name DESC"), [
    { name: "e" },
    { name: "b" },
    { name: "d" },
    { name: "c" },
    { name: "a" },
  ]);
});

test("orders by a column that is not selected", () => {
  assert.deepEqual(query(people, "SELECT name FROM t ORDER BY age DESC"), [
    { name: "Di" },
    { name: "Ada" },
    { name: "Cy" },
    { name: "Bo" },
  ]);
});

test("applies offset and limit after sorting", () => {
  assert.deepEqual(
    query(people, "SELECT name FROM t ORDER BY name ASC LIMIT 2 OFFSET 1"),
    [{ name: "Bo" }, { name: "Cy" }],
  );
  assert.deepEqual(query(people, "SELECT name FROM t ORDER BY name ASC LIMIT 0"), []);
  assert.deepEqual(query(people, "SELECT name FROM t LIMIT 2"), [
    { name: "Ada" },
    { name: "Bo" },
  ]);
  assert.deepEqual(
    query(people, "SELECT name FROM t ORDER BY name ASC LIMIT 2 OFFSET 10"),
    [],
  );
});

test("parses negative number literals", () => {
  const rows: Row[] = [{ t: -3 }, { t: 2 }, { t: 0 }];
  assert.deepEqual(query(rows, "SELECT t FROM t WHERE t < -1"), [{ t: -3 }]);
  assert.deepEqual(query(rows, "SELECT t FROM t WHERE t >= -3"), [{ t: -3 }, { t: 2 }, { t: 0 }]);
});

test("rejects invalid queries", () => {
  const bad = [
    "",
    "SELECT FROM t",
    "SELECT a FROM x",
    "SELECT a FROM T",
    "SELECT a b FROM t",
    "SELECT a, FROM t",
    "SELECT *, a FROM t",
    "SELECT a FROM t WHERE",
    "SELECT a FROM t WHERE a = ",
    "SELECT a FROM t WHERE a = 'x",
    "SELECT a FROM t WHERE a = 1 AND",
    "SELECT a FROM t WHERE a = 1 OR b = 2",
    "SELECT a FROM t WHERE a != 1 AND",
    "SELECT a FROM t ORDER BY",
    "SELECT a FROM t ORDER BY a SIDEWAYS",
    "SELECT a FROM t OFFSET 2",
    "SELECT a FROM t LIMIT -1",
    "SELECT a FROM t LIMIT 1 OFFSET -1",
    "SELECT a FROM t LIMIT 1.5",
    "SELECT a FROM t LIMIT 1 OFFSET 2 extra",
    "SELECT a FROM t LIMIT 1 ORDER BY a",
    "SELECT a FROM t ORDER BY a ASC LIMIT 1 OFFSET 2 extra",
  ];
  for (const sql of bad) {
    assert.throws(() => query(people, sql), { message: "invalid query" }, JSON.stringify(sql));
    assert.throws(() => query([], sql), { message: "invalid query" }, JSON.stringify(sql));
  }
});

test("does not change the input rows", () => {
  const rows: Row[] = [{ name: "Ada", age: 36 }];
  query(rows, "SELECT age, name FROM t ORDER BY age DESC");
  assert.deepEqual(rows, [{ name: "Ada", age: 36 }]);
});
