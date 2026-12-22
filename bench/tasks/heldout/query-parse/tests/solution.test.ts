import { test } from "node:test";
import assert from "node:assert/strict";
import { parseQuery } from "../src/solution.ts";

test("parses pairs with and without a leading question mark", () => {
  assert.deepEqual(parseQuery("?a=1&b=two"), { a: "1", b: "two" });
  assert.deepEqual(parseQuery("a=1&b=two"), { a: "1", b: "two" });
  assert.deepEqual(parseQuery(""), {});
  assert.deepEqual(parseQuery("?"), {});
});

test("decodes percent escapes and plus signs", () => {
  assert.deepEqual(parseQuery("q=hello+world&tag=a%26b"), {
    q: "hello world",
    tag: "a&b",
  });
  assert.deepEqual(parseQuery("a=%20"), { a: " " });
  assert.deepEqual(parseQuery("a=%7E&b=%25"), { a: "~", b: "%" });
  assert.deepEqual(parseQuery("hello%20world=a%3Db"), { "hello world": "a=b" });
  assert.deepEqual(parseQuery("a=%2b+c"), { a: "+ c" });
});

test("treats a segment without equals as an empty value", () => {
  assert.deepEqual(parseQuery("flag&x="), { flag: "", x: "" });
  assert.deepEqual(parseQuery("a=1&&b=2&"), { a: "1", b: "2" });
  assert.deepEqual(parseQuery("=1"), { "": "1" });
});

test("keeps the last value for duplicate keys", () => {
  assert.deepEqual(parseQuery("a=1&b=3&a=2"), { a: "2", b: "3" });
  assert.deepEqual(Object.keys(parseQuery("a=1&a=2")), ["a"]);
});

test("rejects invalid percent escapes", () => {
  const bad = ["a=%ZZ", "a=%2", "a=%", "a=%00", "a=%1F", "a=%7F", "%G0=1"];
  for (const query of bad) {
    assert.throws(
      () => parseQuery(query),
      { message: "invalid encoding" },
      JSON.stringify(query),
    );
  }
});
