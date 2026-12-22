import { test } from "node:test";
import assert from "node:assert/strict";
import { compareVersions } from "../src/solution.ts";

function expectInvalid(bad: string): void {
  assert.throws(() => compareVersions(bad, "1.0.0"), { message: "invalid version" }, bad);
  assert.throws(() => compareVersions("1.0.0", bad), { message: "invalid version" }, bad);
}

test("orders versions by numeric parts", () => {
  assert.equal(compareVersions("1.2.3", "1.2.4"), -1);
  assert.equal(compareVersions("1.2.4", "1.2.3"), 1);
  assert.equal(compareVersions("1.10.0", "1.9.9"), 1);
  assert.equal(compareVersions("1.9.9", "1.10.0"), -1);
  assert.equal(compareVersions("2.0.0", "1.99.99"), 1);
  assert.equal(compareVersions("0.0.0", "0.0.1"), -1);
});

test("returns zero for equal versions", () => {
  assert.equal(compareVersions("1.2.3", "1.2.3"), 0);
  assert.equal(compareVersions("0.0.0", "0.0.0"), 0);
  assert.equal(compareVersions("10.20.30", "10.20.30"), 0);
});

test("handles large parts without string comparison", () => {
  assert.equal(compareVersions("1.9007199254740993.0", "1.9007199254740992.0"), 1);
  assert.equal(compareVersions("1.9007199254740992.0", "1.9007199254740993.0"), -1);
  assert.equal(compareVersions("2024.1.0", "2023.12.31"), 1);
  assert.equal(compareVersions("999999999999.0.0", "99999999999.999.999"), 1);
});

test("rejects malformed versions", () => {
  const bad = [
    "",
    "1.2",
    "1.2.3.4",
    "01.2.3",
    "1.02.3",
    "1.2.03",
    "1..3",
    ".1.2",
    "1.2.",
    " 1.2.3",
    "1.2.3 ",
    "1.-2.3",
    "+1.2.3",
    "1.2.a",
    "1.2.3-beta",
    "1,2,3",
  ];
  for (const version of bad) {
    expectInvalid(version);
  }
});
