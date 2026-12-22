import { test } from "node:test";
import assert from "node:assert/strict";
import { renderTemplate } from "../src/solution.ts";

test("replaces placeholders in one pass", () => {
  assert.equal(renderTemplate("Hello, {{name}}!", { name: "Ada" }), "Hello, Ada!");
  assert.equal(renderTemplate("{{a}}-{{b}}-{{a}}", { a: "x", b: "y" }), "x-y-x");
  assert.equal(renderTemplate("[{{empty}}]", { empty: "" }), "[]");
  assert.equal(renderTemplate("{{x}}", { x: "{{y}}", y: "no" }), "{{y}}");
});

test("keeps other braces as literal text", () => {
  assert.equal(renderTemplate("plain text", {}), "plain text");
  assert.equal(renderTemplate("See {x} and } here", {}), "See {x} and } here");
  assert.equal(renderTemplate("{{a}}}", { a: "v" }), "v}");
  assert.equal(renderTemplate("}}{{a}}", { a: "v" }), "}}v");
});

test("fails on a missing value", () => {
  assert.throws(() => renderTemplate("{{name}}", {}), { message: "missing value: name" });
  assert.throws(() => renderTemplate("ok {{a}} {{b}}", { a: "1" }), { message: "missing value: b" });
  assert.throws(() => renderTemplate("{{_x1}}", {}), { message: "missing value: _x1" });
});

test("rejects invalid placeholder names", () => {
  const bad = [
    "{{}}",
    "{{ }}",
    "{{ name }}",
    "{{1name}}",
    "{{na-me}}",
    "{{na.me}}",
    "{{a b}}",
    "{{é}}",
  ];
  for (const template of bad) {
    assert.throws(
      () => renderTemplate(template, {}),
      { message: "invalid template" },
      JSON.stringify(template),
    );
  }
});

test("rejects an unclosed placeholder", () => {
  const bad = ["{{", "{{name", "hello {{name", "{{a}", "x {{y"];
  for (const template of bad) {
    assert.throws(
      () => renderTemplate(template, {}),
      { message: "invalid template" },
      JSON.stringify(template),
    );
  }
});
