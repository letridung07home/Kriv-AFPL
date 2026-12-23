import { test } from "node:test";
import assert from "node:assert/strict";
import { aggregateCidrs } from "../src/solution.ts";

test("merges adjacent blocks into a larger block", () => {
  assert.deepEqual(aggregateCidrs(["10.0.0.0/25", "10.0.0.128/25"]), ["10.0.0.0/24"]);
  assert.deepEqual(aggregateCidrs(["192.168.1.0/24", "192.168.0.0/24"]), ["192.168.0.0/23"]);
  assert.deepEqual(
    aggregateCidrs(["172.16.2.0/24", "172.16.0.0/24", "172.16.1.0/24", "172.16.3.0/24"]),
    ["172.16.0.0/22"],
  );
  assert.deepEqual(
    aggregateCidrs(["192.168.0.0/25", "192.168.0.128/26", "192.168.0.192/26"]),
    ["192.168.0.0/24"],
  );
});

test("merges overlapping and contained ranges", () => {
  assert.deepEqual(aggregateCidrs(["10.1.2.0/24", "10.0.0.0/8", "10.0.0.1/32"]), ["10.0.0.0/8"]);
  assert.deepEqual(
    aggregateCidrs(["192.168.1.0/24", "192.168.1.0/25", "192.168.1.128/25"]),
    ["192.168.1.0/24"],
  );
  assert.deepEqual(aggregateCidrs(["172.16.5.0/24", "172.16.4.0/23"]), ["172.16.4.0/23"]);
  assert.deepEqual(
    aggregateCidrs(["10.0.0.130/25", "10.0.0.0/24", "10.0.0.255/32"]),
    ["10.0.0.0/24"],
  );
});

test("merges duplicates and sorts output", () => {
  assert.deepEqual(
    aggregateCidrs(["10.0.2.0/24", "10.0.0.0/24", "10.0.2.0/24", "10.0.1.0/24"]),
    ["10.0.0.0/23", "10.0.2.0/24"],
  );
  assert.deepEqual(
    aggregateCidrs(["10.0.9.0/24", "10.0.8.0/24", "10.0.9.5/32"]),
    ["10.0.8.0/23"],
  );
  assert.deepEqual(aggregateCidrs(["192.168.1.0/24", "192.168.1.0/24"]), ["192.168.1.0/24"]);
  assert.deepEqual(
    aggregateCidrs(["192.168.1.128/25", "192.168.0.0/24", "192.168.1.128/25"]),
    ["192.168.0.0/24", "192.168.1.128/25"],
  );
});

test("keeps separate ranges with a gap", () => {
  assert.deepEqual(
    aggregateCidrs(["10.0.0.0/25", "10.0.0.192/26"]),
    ["10.0.0.0/25", "10.0.0.192/26"],
  );
  assert.deepEqual(
    aggregateCidrs(["10.0.0.0/24", "10.0.2.0/24", "10.0.3.0/24"]),
    ["10.0.0.0/24", "10.0.2.0/23"],
  );
  assert.deepEqual(
    aggregateCidrs(["192.168.1.0/25", "192.168.1.192/26"]),
    ["192.168.1.0/25", "192.168.1.192/26"],
  );
  assert.deepEqual(
    aggregateCidrs(["10.0.0.0/25", "10.0.0.128/26"]),
    ["10.0.0.0/25", "10.0.0.128/26"],
  );
});

test("splits unaligned coverage into minimal blocks", () => {
  assert.deepEqual(
    aggregateCidrs(["10.0.0.0/26", "10.0.0.64/27", "10.0.0.96/27"]),
    ["10.0.0.0/25"],
  );
  assert.deepEqual(
    aggregateCidrs([
      "10.0.0.0/25",
      "10.0.0.128/26",
      "10.0.0.192/27",
      "10.0.0.224/28",
      "10.0.0.240/29",
      "10.0.0.248/30",
      "10.0.0.252/31",
      "10.0.0.254/32",
      "10.0.0.255/32",
    ]),
    ["10.0.0.0/24"],
  );
  assert.deepEqual(aggregateCidrs(["10.0.0.0/23", "10.0.2.0/24"]), ["10.0.0.0/23", "10.0.2.0/24"]);
  assert.deepEqual(aggregateCidrs(["10.0.0.4/30", "10.0.0.8/30"]), ["10.0.0.4/30", "10.0.0.8/30"]);
  assert.deepEqual(
    aggregateCidrs(["192.168.0.64/26", "192.168.0.128/26"]),
    ["192.168.0.64/26", "192.168.0.128/26"],
  );
});

test("handles /0 and /32 boundaries", () => {
  assert.deepEqual(aggregateCidrs(["0.0.0.0/0", "10.0.0.1/32"]), ["0.0.0.0/0"]);
  assert.deepEqual(aggregateCidrs(["255.255.255.255/32"]), ["255.255.255.255/32"]);
  assert.deepEqual(aggregateCidrs(["0.0.0.0/32"]), ["0.0.0.0/32"]);
  assert.deepEqual(aggregateCidrs(["0.0.0.0/1", "128.0.0.0/1"]), ["0.0.0.0/0"]);
  assert.deepEqual(aggregateCidrs(["10.0.0.1/32", "10.0.0.2/32"]), ["10.0.0.1/32", "10.0.0.2/32"]);
  assert.deepEqual(
    aggregateCidrs(["255.255.255.254/32", "255.255.255.255/32"]),
    ["255.255.255.254/31"],
  );
  assert.deepEqual(aggregateCidrs(["0.0.0.0/0"]), ["0.0.0.0/0"]);
});

test("clears host bits before merging", () => {
  assert.deepEqual(aggregateCidrs(["10.0.0.5/24"]), ["10.0.0.0/24"]);
  assert.deepEqual(aggregateCidrs(["192.168.1.130/25"]), ["192.168.1.128/25"]);
  assert.deepEqual(aggregateCidrs(["10.0.0.7/29", "10.0.0.9/29"]), ["10.0.0.0/28"]);
  assert.deepEqual(aggregateCidrs(["172.16.255.255/12"]), ["172.16.0.0/12"]);
  assert.deepEqual(aggregateCidrs(["10.255.255.255/8"]), ["10.0.0.0/8"]);
});

test("returns an empty list for empty input", () => {
  assert.deepEqual(aggregateCidrs([]), []);
});

test("rejects malformed CIDR strings", () => {
  const invalid = [
    "",
    "10.0.0.0",
    "10.0.0.0/",
    "/24",
    "10.0.0.0/33",
    "10.0.0.0/-1",
    "10.0.0.0/01",
    "10.0.0.0/00",
    "256.0.0.0/24",
    "10.0.0.01/24",
    "10.0.0.00/24",
    "10.0.0.0/24/1",
    " 10.0.0.0/24",
    "10.0.0.0/24 ",
    "10.0.0.0 /24",
    "10.0.0.0/ 24",
    "10.0..0.0/24",
    "1.2.3/24",
    "1.2.3.4.5/24",
    "a.b.c.d/24",
    "+1.2.3.4/24",
    "10.0.0.0/2a",
  ];
  for (const entry of invalid) {
    assert.throws(() => aggregateCidrs([entry]), { message: "invalid cidr" });
  }
});

test("rejects any invalid entry in a non-empty list", () => {
  assert.throws(() => aggregateCidrs(["10.0.0.0/24", "bad", "10.0.1.0/24"]), {
    message: "invalid cidr",
  });
  assert.throws(() => aggregateCidrs(["bad", "10.0.0.0/24"]), { message: "invalid cidr" });
  assert.throws(() => aggregateCidrs(["10.0.0.0/24", "10.0.0.0/33"]), { message: "invalid cidr" });
  assert.throws(() => aggregateCidrs(["10.0.0.0/24", ""]), { message: "invalid cidr" });
});
