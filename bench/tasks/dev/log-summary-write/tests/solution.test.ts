import { test } from "node:test";
import assert from "node:assert/strict";
import { summarizeLog } from "../src/solution.ts";
import type { FileSystem } from "../src/solution.ts";

function fakeFs(files: Record<string, string>) {
  const store = new Map<string, string>(Object.entries(files));
  const writes: { path: string; text: string }[] = [];
  const fs: FileSystem = {
    async readText(path: string): Promise<string | null> {
      return store.has(path) ? (store.get(path) as string) : null;
    },
    async writeText(path: string, text: string): Promise<void> {
      writes.push({ path, text });
      store.set(path, text);
    },
  };
  return { fs, writes };
}

const LOG_PATH = "/logs/access.log";
const OUT_PATH = "/logs/summary.json";

test("counts levels and writes the exact summary text", async () => {
  const { fs, writes } = fakeFs({
    [LOG_PATH]: "INFO started\nWARN slow request\nINFO done\n",
  });
  const summary = await summarizeLog(fs, LOG_PATH, OUT_PATH);
  assert.deepEqual(summary, { INFO: 2, WARN: 1, ERROR: 0 });
  assert.deepEqual(Object.keys(summary), ["INFO", "WARN", "ERROR"]);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].path, OUT_PATH);
  assert.equal(writes[0].text, '{\n  "INFO": 2,\n  "WARN": 1,\n  "ERROR": 0\n}\n');
});

test("counts ERROR lines and ignores blank lines", async () => {
  const { fs, writes } = fakeFs({
    [LOG_PATH]: "\nERROR boom\n   \nERROR again\n\t\nINFO ok\n",
  });
  assert.deepEqual(await summarizeLog(fs, LOG_PATH, OUT_PATH), {
    INFO: 1,
    WARN: 0,
    ERROR: 2,
  });
  assert.equal(writes[0].text, '{\n  "INFO": 1,\n  "WARN": 0,\n  "ERROR": 2\n}\n');
});

test("accepts tabs and extra spaces after the level", async () => {
  const { fs } = fakeFs({ [LOG_PATH]: "INFO\tdone\nWARN    slow request\n" });
  assert.deepEqual(await summarizeLog(fs, LOG_PATH, OUT_PATH), {
    INFO: 1,
    WARN: 1,
    ERROR: 0,
  });
});

test("handles an empty log", async () => {
  const { fs, writes } = fakeFs({ [LOG_PATH]: "" });
  assert.deepEqual(await summarizeLog(fs, LOG_PATH, OUT_PATH), {
    INFO: 0,
    WARN: 0,
    ERROR: 0,
  });
  assert.equal(writes[0].text, '{\n  "INFO": 0,\n  "WARN": 0,\n  "ERROR": 0\n}\n');
});

test("rejects a missing log without writing", async () => {
  const { fs, writes } = fakeFs({});
  await assert.rejects(summarizeLog(fs, LOG_PATH, OUT_PATH), { message: "log not found" });
  assert.deepEqual(writes, []);
});

test("rejects invalid lines without writing", async () => {
  const badLogs = [
    "DEBUG hi\n",
    "info hi\n",
    "INFO\n",
    "INFO   \n",
    " INFO hi\n",
    "WARN\t\n",
    "ERROR boom\nINFO\n",
  ];
  for (const log of badLogs) {
    const { fs, writes } = fakeFs({ [LOG_PATH]: log });
    await assert.rejects(
      summarizeLog(fs, LOG_PATH, OUT_PATH),
      { message: "invalid log line" },
      JSON.stringify(log),
    );
    assert.deepEqual(writes, [], JSON.stringify(log));
  }
});
