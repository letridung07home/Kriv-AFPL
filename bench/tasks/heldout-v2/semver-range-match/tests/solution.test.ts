import { test } from "node:test";
import assert from "node:assert/strict";
import { satisfiesRange } from "../src/solution.ts";

test("matches exact versions and ignores build metadata", () => {
  assert.equal(satisfiesRange("1.2.3", "1.2.3"), true);
  assert.equal(satisfiesRange("1.2.3", "=1.2.3"), true);
  assert.equal(satisfiesRange("1.2.4", "1.2.3"), false);
  assert.equal(satisfiesRange("1.2.2", "1.2.3"), false);
  assert.equal(satisfiesRange("1.2.3+build.7", "1.2.3"), true);
  assert.equal(satisfiesRange("1.2.3-alpha+build.01", "1.2.3-alpha"), true);
  assert.equal(satisfiesRange("1.2.3-alpha.1+sha.abc", "1.2.3-alpha.1"), true);
  assert.equal(satisfiesRange("1.2.3", "1.2.3-alpha"), false);
  assert.equal(satisfiesRange("1.2.3-alpha", "1.2.3-alpha.1"), false);
});

test("orders prerelease versions by precedence", () => {
  const ordered = [
    "1.0.0-1",
    "1.0.0-alpha",
    "1.0.0-alpha.1",
    "1.0.0-alpha.beta",
    "1.0.0-beta",
    "1.0.0-beta.2",
    "1.0.0-beta.11",
    "1.0.0-rc.1",
  ];
  for (const version of ordered) {
    assert.equal(satisfiesRange(version, ">=1.0.0-1 <1.0.0"), true, version);
  }
  assert.equal(satisfiesRange("1.0.0", ">=1.0.0-1 <1.0.0"), false);
  assert.equal(satisfiesRange("1.0.0-alpha.1", ">=1.0.0-alpha.1 <1.0.0-beta"), true);
  assert.equal(satisfiesRange("1.0.0-alpha.beta", ">=1.0.0-alpha.1 <1.0.0-beta"), true);
  assert.equal(satisfiesRange("1.0.0-beta.2", ">=1.0.0-alpha.1 <1.0.0-beta"), false);
  assert.equal(satisfiesRange("1.0.0-alpha", ">=1.0.0-alpha.1 <1.0.0-beta"), false);
  assert.equal(satisfiesRange("1.0.0-1", ">=1.0.0-1 <=1.0.0-alpha"), true);
  assert.equal(satisfiesRange("1.0.0-2", ">=1.0.0-1 <=1.0.0-alpha"), true);
  assert.equal(satisfiesRange("1.0.0-alpha", ">=1.0.0-1 <=1.0.0-alpha"), true);
  assert.equal(satisfiesRange("1.0.0-alpha.1", ">=1.0.0-1 <=1.0.0-alpha"), false);
  assert.equal(satisfiesRange("1.0.0-0", ">=1.0.0-1 <=1.0.0-alpha"), false);
  assert.equal(satisfiesRange("1.0.0-beta.11", ">1.0.0-beta.2 <1.0.0-rc.1"), true);
  assert.equal(satisfiesRange("1.0.0-beta.2", ">1.0.0-beta.2 <1.0.0-rc.1"), false);
  assert.equal(satisfiesRange("1.0.0-rc.1", ">1.0.0-beta.2 <1.0.0-rc.1"), false);
});

test("handles caret ranges", () => {
  assert.equal(satisfiesRange("1.2.3", "^1.2.3"), true);
  assert.equal(satisfiesRange("1.2.4", "^1.2.3"), true);
  assert.equal(satisfiesRange("1.9.9", "^1.2.3"), true);
  assert.equal(satisfiesRange("1.2.2", "^1.2.3"), false);
  assert.equal(satisfiesRange("2.0.0", "^1.2.3"), false);
  assert.equal(satisfiesRange("1.2.3-beta", "^1.2.3"), false);
  assert.equal(satisfiesRange("1.2.4-beta", "^1.2.3"), false);
  assert.equal(satisfiesRange("0.2.3", "^0.2.3"), true);
  assert.equal(satisfiesRange("0.2.9", "^0.2.3"), true);
  assert.equal(satisfiesRange("0.3.0", "^0.2.3"), false);
  assert.equal(satisfiesRange("0.2.2", "^0.2.3"), false);
  assert.equal(satisfiesRange("0.0.3", "^0.0.3"), true);
  assert.equal(satisfiesRange("0.0.4", "^0.0.3"), false);
  assert.equal(satisfiesRange("0.0.9", "^0.0.3"), false);
  assert.equal(satisfiesRange("0.0.2", "^0.0.3"), false);
  assert.equal(satisfiesRange("1.2.0", "^1.2"), true);
  assert.equal(satisfiesRange("1.9.9", "^1.2"), true);
  assert.equal(satisfiesRange("1.1.9", "^1.2"), false);
  assert.equal(satisfiesRange("2.0.0", "^1.2"), false);
  assert.equal(satisfiesRange("1.0.0", "^1"), true);
  assert.equal(satisfiesRange("1.9.9", "^1"), true);
  assert.equal(satisfiesRange("2.0.0", "^1"), false);
  assert.equal(satisfiesRange("0.2.0", "^0.2"), true);
  assert.equal(satisfiesRange("0.2.9", "^0.2"), true);
  assert.equal(satisfiesRange("0.3.0", "^0.2"), false);
  assert.equal(satisfiesRange("0.1.9", "^0.2"), false);
  assert.equal(satisfiesRange("0.0.0", "^0.0"), true);
  assert.equal(satisfiesRange("0.0.9", "^0.0"), true);
  assert.equal(satisfiesRange("0.1.0", "^0.0"), false);
  assert.equal(satisfiesRange("0.0.0", "^0"), true);
  assert.equal(satisfiesRange("0.9.9", "^0"), true);
  assert.equal(satisfiesRange("1.0.0", "^0"), false);
  assert.equal(satisfiesRange("1.2.3-beta.2", "^1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.3-beta.4", "^1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.3", "^1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.4", "^1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.3-beta.1", "^1.2.3-beta.2"), false);
  assert.equal(satisfiesRange("1.2.4-beta.1", "^1.2.3-beta.2"), false);
  assert.equal(satisfiesRange("2.0.0", "^1.2.3-beta.2"), false);
  assert.equal(satisfiesRange("1.0.0", "^1.x"), true);
  assert.equal(satisfiesRange("1.9.9", "^1.x"), true);
  assert.equal(satisfiesRange("2.0.0", "^1.x"), false);
  assert.equal(satisfiesRange("1.2.0", "^1.2.x"), true);
  assert.equal(satisfiesRange("1.9.9", "^1.2.x"), true);
  assert.equal(satisfiesRange("1.1.9", "^1.2.x"), false);
});

test("handles tilde ranges", () => {
  assert.equal(satisfiesRange("1.2.3", "~1.2.3"), true);
  assert.equal(satisfiesRange("1.2.9", "~1.2.3"), true);
  assert.equal(satisfiesRange("1.3.0", "~1.2.3"), false);
  assert.equal(satisfiesRange("1.2.2", "~1.2.3"), false);
  assert.equal(satisfiesRange("1.2.0", "~1.2"), true);
  assert.equal(satisfiesRange("1.2.9", "~1.2"), true);
  assert.equal(satisfiesRange("1.3.0", "~1.2"), false);
  assert.equal(satisfiesRange("1.1.9", "~1.2"), false);
  assert.equal(satisfiesRange("1.0.0", "~1"), true);
  assert.equal(satisfiesRange("1.9.9", "~1"), true);
  assert.equal(satisfiesRange("2.0.0", "~1"), false);
  assert.equal(satisfiesRange("0.2.3", "~0.2.3"), true);
  assert.equal(satisfiesRange("0.2.9", "~0.2.3"), true);
  assert.equal(satisfiesRange("0.3.0", "~0.2.3"), false);
  assert.equal(satisfiesRange("0.0.3", "~0.0.3"), true);
  assert.equal(satisfiesRange("0.0.9", "~0.0.3"), true);
  assert.equal(satisfiesRange("0.1.0", "~0.0.3"), false);
  assert.equal(satisfiesRange("1.2.3-beta.2", "~1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.3-beta.4", "~1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.3", "~1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.9", "~1.2.3-beta.2"), true);
  assert.equal(satisfiesRange("1.2.3-beta.1", "~1.2.3-beta.2"), false);
  assert.equal(satisfiesRange("1.2.4-beta.1", "~1.2.3-beta.2"), false);
  assert.equal(satisfiesRange("1.3.0", "~1.2.3-beta.2"), false);
  assert.equal(satisfiesRange("1.2.0", "~1.2.x"), true);
  assert.equal(satisfiesRange("1.2.9", "~1.2.x"), true);
  assert.equal(satisfiesRange("1.3.0", "~1.2.x"), false);
});

test("handles partial versions and wildcards", () => {
  assert.equal(satisfiesRange("1.0.0", "1"), true);
  assert.equal(satisfiesRange("1.9.9", "1"), true);
  assert.equal(satisfiesRange("0.9.9", "1"), false);
  assert.equal(satisfiesRange("2.0.0", "1"), false);
  assert.equal(satisfiesRange("1.0.0-beta", "1"), false);
  assert.equal(satisfiesRange("1.0.0", "=1"), true);
  assert.equal(satisfiesRange("2.0.0", "=1"), false);
  assert.equal(satisfiesRange("1.2.0", "1.2"), true);
  assert.equal(satisfiesRange("1.2.9", "1.2"), true);
  assert.equal(satisfiesRange("1.3.0", "1.2"), false);
  assert.equal(satisfiesRange("1.1.9", "1.2"), false);
  assert.equal(satisfiesRange("1.2.3-beta", "1.2"), false);
  assert.equal(satisfiesRange("1.2.0", "1.2.x"), true);
  assert.equal(satisfiesRange("1.2.9", "1.2.x"), true);
  assert.equal(satisfiesRange("1.3.0", "1.2.x"), false);
  assert.equal(satisfiesRange("1.0.0", "1.x"), true);
  assert.equal(satisfiesRange("1.9.9", "1.x"), true);
  assert.equal(satisfiesRange("2.0.0", "1.x"), false);
  assert.equal(satisfiesRange("1.0.0", "1.x.x"), true);
  assert.equal(satisfiesRange("1.9.9", "1.x.x"), true);
  assert.equal(satisfiesRange("2.0.0", "1.x.x"), false);
  assert.equal(satisfiesRange("0.0.0", "*"), true);
  assert.equal(satisfiesRange("1.2.3", "*"), true);
  assert.equal(satisfiesRange("99.0.0", "*"), true);
  assert.equal(satisfiesRange("1.2.3-alpha", "*"), false);
  assert.equal(satisfiesRange("1.2.3", "x"), true);
  assert.equal(satisfiesRange("1.2.3-alpha", "x"), false);
  assert.equal(satisfiesRange("1.2.3", "X"), true);
  assert.equal(satisfiesRange("0.0.0-alpha", "X"), false);
  assert.equal(satisfiesRange("1.2.3", "=*"), true);
  assert.equal(satisfiesRange("1.2.3", "1.2.*"), true);
  assert.equal(satisfiesRange("1.3.0", "1.2.*"), false);
});

test("expands inequality comparators with partials", () => {
  assert.equal(satisfiesRange("1.3.0", ">1.2"), true);
  assert.equal(satisfiesRange("1.2.9", ">1.2"), false);
  assert.equal(satisfiesRange("1.2.0", ">1.2"), false);
  assert.equal(satisfiesRange("2.0.0", ">1"), true);
  assert.equal(satisfiesRange("1.9.9", ">1"), false);
  assert.equal(satisfiesRange("1.2.0", ">=1.2"), true);
  assert.equal(satisfiesRange("1.1.9", ">=1.2"), false);
  assert.equal(satisfiesRange("1.0.0", ">=1"), true);
  assert.equal(satisfiesRange("0.9.9", ">=1"), false);
  assert.equal(satisfiesRange("1.1.9", "<1.2"), true);
  assert.equal(satisfiesRange("1.2.0", "<1.2"), false);
  assert.equal(satisfiesRange("0.9.9", "<1"), true);
  assert.equal(satisfiesRange("1.0.0", "<1"), false);
  assert.equal(satisfiesRange("1.2.0", "<=1.2"), true);
  assert.equal(satisfiesRange("1.2.9", "<=1.2"), true);
  assert.equal(satisfiesRange("1.3.0", "<=1.2"), false);
  assert.equal(satisfiesRange("1.9.9", "<=1"), true);
  assert.equal(satisfiesRange("2.0.0", "<=1"), false);
  assert.equal(satisfiesRange("1.2.9", "<=1.2.x"), true);
  assert.equal(satisfiesRange("1.3.0", "<=1.2.x"), false);
  assert.equal(satisfiesRange("1.3.0", ">1.2.x"), true);
  assert.equal(satisfiesRange("1.2.9", ">1.2.x"), false);
  assert.equal(satisfiesRange("1.1.9", "<1.2.x"), true);
  assert.equal(satisfiesRange("1.2.0", "<1.2.x"), false);
  assert.equal(satisfiesRange("1.2.3", ">=*"), true);
  assert.equal(satisfiesRange("1.2.3-alpha", ">=*"), false);
  assert.equal(satisfiesRange("0.0.0", "<=*"), true);
  assert.equal(satisfiesRange("1.2.3", "<=*"), true);
  assert.equal(satisfiesRange("1.2.3-alpha", "<=*"), false);
  assert.equal(satisfiesRange("1.2.4", ">1.2.3"), true);
  assert.equal(satisfiesRange("1.2.3", ">1.2.3"), false);
  assert.equal(satisfiesRange("1.2.4-beta", ">1.2.3"), false);
  assert.equal(satisfiesRange("1.2.3", "<=1.2.3"), true);
  assert.equal(satisfiesRange("1.2.4", "<=1.2.3"), false);
});

test("supports hyphen ranges", () => {
  assert.equal(satisfiesRange("1.2.3", "1.2.3 - 2.3.4"), true);
  assert.equal(satisfiesRange("1.5.0", "1.2.3 - 2.3.4"), true);
  assert.equal(satisfiesRange("2.3.4", "1.2.3 - 2.3.4"), true);
  assert.equal(satisfiesRange("1.2.2", "1.2.3 - 2.3.4"), false);
  assert.equal(satisfiesRange("2.3.5", "1.2.3 - 2.3.4"), false);
  assert.equal(satisfiesRange("1.2.0", "1.2 - 2.3"), true);
  assert.equal(satisfiesRange("1.2.9", "1.2 - 2.3"), true);
  assert.equal(satisfiesRange("2.3.0", "1.2 - 2.3"), true);
  assert.equal(satisfiesRange("2.3.9", "1.2 - 2.3"), true);
  assert.equal(satisfiesRange("1.1.9", "1.2 - 2.3"), false);
  assert.equal(satisfiesRange("2.4.0", "1.2 - 2.3"), false);
  assert.equal(satisfiesRange("1.0.0", "1 - 2"), true);
  assert.equal(satisfiesRange("2.9.9", "1 - 2"), true);
  assert.equal(satisfiesRange("0.9.9", "1 - 2"), false);
  assert.equal(satisfiesRange("3.0.0", "1 - 2"), false);
  assert.equal(satisfiesRange("1.2.3", "1.2.3 - 2.3"), true);
  assert.equal(satisfiesRange("2.3.9", "1.2.3 - 2.3"), true);
  assert.equal(satisfiesRange("2.4.0", "1.2.3 - 2.3"), false);
  assert.equal(satisfiesRange("1.2.0", "1.2 - 2.3.4"), true);
  assert.equal(satisfiesRange("2.3.4", "1.2 - 2.3.4"), true);
  assert.equal(satisfiesRange("2.3.5", "1.2 - 2.3.4"), false);
  assert.equal(satisfiesRange("1.1.9", "1.2 - 2.3.4"), false);
  assert.equal(satisfiesRange("1.0.0", "1.0.0 - 2.0.0-rc.1"), true);
  assert.equal(satisfiesRange("1.5.0", "1.0.0 - 2.0.0-rc.1"), true);
  assert.equal(satisfiesRange("2.0.0-rc.1", "1.0.0 - 2.0.0-rc.1"), true);
  assert.equal(satisfiesRange("2.0.0-rc.2", "1.0.0 - 2.0.0-rc.1"), false);
  assert.equal(satisfiesRange("2.0.0", "1.0.0 - 2.0.0-rc.1"), false);
  assert.equal(satisfiesRange("1.0.0-beta", "1.0.0 - 2.0.0-rc.1"), false);
  assert.equal(satisfiesRange("1.5.0-beta", "1.0.0 - 2.0.0-rc.1"), false);
  assert.equal(satisfiesRange("1.0.0-alpha", "1.0.0-alpha - 1.0.0"), true);
  assert.equal(satisfiesRange("1.0.0-beta", "1.0.0-alpha - 1.0.0"), true);
  assert.equal(satisfiesRange("1.0.0", "1.0.0-alpha - 1.0.0"), true);
  assert.equal(satisfiesRange("1.0.1", "1.0.0-alpha - 1.0.0"), false);
  assert.equal(satisfiesRange("0.9.9", "1.0.0-alpha - 1.0.0"), false);
});

test("combines comparators with AND and alternatives with OR", () => {
  assert.equal(satisfiesRange("1.2.3", ">=1.2.3 <2.0.0"), true);
  assert.equal(satisfiesRange("1.9.9", ">=1.2.3 <2.0.0"), true);
  assert.equal(satisfiesRange("2.0.0", ">=1.2.3 <2.0.0"), false);
  assert.equal(satisfiesRange("1.2.2", ">=1.2.3 <2.0.0"), false);
  const alt = ">=1.2.3 <1.5.0 || >=2.0.0 <2.1.0";
  assert.equal(satisfiesRange("1.2.3", alt), true);
  assert.equal(satisfiesRange("1.4.9", alt), true);
  assert.equal(satisfiesRange("1.5.0", alt), false);
  assert.equal(satisfiesRange("1.9.9", alt), false);
  assert.equal(satisfiesRange("2.0.0", alt), true);
  assert.equal(satisfiesRange("2.0.9", alt), true);
  assert.equal(satisfiesRange("2.1.0", alt), false);
  assert.equal(satisfiesRange("1.2.3", "1.2.3 || 2.0.0"), true);
  assert.equal(satisfiesRange("2.0.0", "1.2.3 || 2.0.0"), true);
  assert.equal(satisfiesRange("1.2.4", "1.2.3 || 2.0.0"), false);
  assert.equal(satisfiesRange("2.0.1", "1.2.3 || 2.0.0"), false);
  assert.equal(satisfiesRange("1.2.3", ">=1.0.0 1.2.3"), true);
  assert.equal(satisfiesRange("1.2.4", ">=1.0.0 1.2.3"), false);
  assert.equal(satisfiesRange("1.0.0", ">=1.0.0 1.2.3"), false);
  const two = ">=1.0.0 <2.0.0 || >=3.0.0";
  assert.equal(satisfiesRange("0.9.9", two), false);
  assert.equal(satisfiesRange("1.0.0", two), true);
  assert.equal(satisfiesRange("1.9.9", two), true);
  assert.equal(satisfiesRange("2.0.0", two), false);
  assert.equal(satisfiesRange("2.9.9", two), false);
  assert.equal(satisfiesRange("3.0.0", two), true);
  assert.equal(satisfiesRange("4.0.0", two), true);
  const pre = ">=1.2.3-beta.1 <2.0.0";
  assert.equal(satisfiesRange("1.2.3-beta.1", pre), true);
  assert.equal(satisfiesRange("1.2.3-beta.2", pre), true);
  assert.equal(satisfiesRange("1.2.3", pre), true);
  assert.equal(satisfiesRange("1.9.9", pre), true);
  assert.equal(satisfiesRange("1.2.4-beta.1", pre), false);
  assert.equal(satisfiesRange("1.2.3-beta.0", pre), false);
  assert.equal(satisfiesRange("2.0.0", pre), false);
  assert.equal(satisfiesRange("1.5.0", "  >=1.0.0   <2.0.0  "), true);
  assert.equal(satisfiesRange("2.0.0", "  >=1.0.0   <2.0.0  "), false);
});

test("applies the prerelease rule to comparator sets", () => {
  assert.equal(satisfiesRange("1.0.0", ">=1.0.0"), true);
  assert.equal(satisfiesRange("1.0.0-alpha", ">=1.0.0"), false);
  assert.equal(satisfiesRange("1.1.0-beta", ">=1.0.0"), false);
  assert.equal(satisfiesRange("2.0.0-rc.1", ">=1.0.0"), false);
  const alpha = ">=1.0.0-alpha";
  assert.equal(satisfiesRange("1.0.0-alpha", alpha), true);
  assert.equal(satisfiesRange("1.0.0-beta", alpha), true);
  assert.equal(satisfiesRange("1.0.0", alpha), true);
  assert.equal(satisfiesRange("1.1.0", alpha), true);
  assert.equal(satisfiesRange("1.1.0-beta", alpha), false);
  assert.equal(satisfiesRange("2.0.0-rc.1", alpha), false);
  assert.equal(satisfiesRange("1.0.0", "*"), true);
  assert.equal(satisfiesRange("1.0.0-alpha", "*"), false);
  const ors = ">=1.0.0-alpha || >=2.0.0";
  assert.equal(satisfiesRange("1.0.0-beta", ors), true);
  assert.equal(satisfiesRange("2.0.0", ors), true);
  assert.equal(satisfiesRange("2.0.0-beta", ors), false);
  assert.equal(satisfiesRange("1.5.0-beta", ors), false);
  assert.equal(satisfiesRange("1.5.0", ors), true);
  const both = ">=1.0.0-alpha || >=2.0.0-beta";
  assert.equal(satisfiesRange("2.0.0-beta", both), true);
  assert.equal(satisfiesRange("2.0.0-rc.1", both), true);
  assert.equal(satisfiesRange("2.1.0-beta", both), false);
  assert.equal(satisfiesRange("1.5.0-beta", both), false);
  const caret = "^1.2.3-beta.1";
  assert.equal(satisfiesRange("1.2.3-beta.1", caret), true);
  assert.equal(satisfiesRange("1.2.3-beta.2", caret), true);
  assert.equal(satisfiesRange("1.2.4-beta.1", caret), false);
  assert.equal(satisfiesRange("1.3.0-beta.1", caret), false);
  assert.equal(satisfiesRange("1.2.3", caret), true);
  assert.equal(satisfiesRange("1.3.0", caret), true);
  assert.equal(satisfiesRange("2.0.0", caret), false);
  const tilde = "~1.2.3-beta.1";
  assert.equal(satisfiesRange("1.2.3-beta.2", tilde), true);
  assert.equal(satisfiesRange("1.2.4-beta.1", tilde), false);
  assert.equal(satisfiesRange("1.2.3", tilde), true);
  assert.equal(satisfiesRange("1.2.9", tilde), true);
  assert.equal(satisfiesRange("1.3.0", tilde), false);
});

test("rejects malformed versions and ranges", () => {
  const badVersions = [
    "",
    "1",
    "1.2",
    "01.2.3",
    "1.02.3",
    "1.2.03",
    "1.2.3-",
    "1.2.3-alpha..1",
    "1.2.3-01",
    "1.2.3-beta.01",
    "1.2.3+",
    "1.2.3+a..b",
    "1.2.3+build+meta",
    "v1.2.3",
    " 1.2.3",
    "1.2.3 ",
    "1.2.3-alpha_1",
    "1.2.3.4",
    "-1.2.3",
    "1.2.3-alpha+",
  ];
  for (const version of badVersions) {
    assert.throws(() => satisfiesRange(version, "1.2.3"), { message: "invalid version" }, version);
  }
  assert.throws(() => satisfiesRange("bad", "bad range!"), { message: "invalid version" });
  const badRanges = [
    "",
    "   ",
    ">=",
    "^",
    "~",
    ">",
    "<",
    "=",
    ">=1.2.3 ||",
    "|| >=1.2.3",
    "1.x.3",
    "x.1",
    "1.2.3 -",
    "- 1.2.3",
    "1.2.3 - 2.3.4 >=1.0.0",
    "1.2.3 - 2.3.4 - 3.0.0",
    ">*",
    "<*",
    ">=01.2.3",
    "^1.2.3-",
    "~1.x.2",
    ">=1.2.3 || || <2.0.0",
    ">= 1.2.3",
    "^1.2-beta",
    "1.2.3+build",
    "1.2.3 || 2.0.0 -",
    "1.2.3\t<2.0.0",
    "1.2.3 && 2.0.0",
    ">=1.2.3-01",
    "1.2.3 - *",
    "1.2.3 - ^2.0.0",
    "bad range!",
  ];
  for (const range of badRanges) {
    assert.throws(() => satisfiesRange("1.2.3", range), { message: "invalid range" }, range);
  }
});
