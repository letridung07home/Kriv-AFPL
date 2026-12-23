import { test } from "node:test";
import assert from "node:assert/strict";
import { summarizeLogs } from "../src/solution.ts";
import type { FileSystem } from "../src/solution.ts";

function fakeFs(files: Record<string, string>, names: string[]) {
  const store = new Map<string, string>(Object.entries(files));
  const folders = new Set<string>(["logs"]);
  for (const key of Object.keys(files)) {
    const idx = key.lastIndexOf("/");
    if (idx > 0) folders.add(key.slice(0, idx));
  }
  const reads: string[] = [];
  const writes: { path: string; text: string }[] = [];
  const fs: FileSystem = {
    async readText(path: string): Promise<string | null> {
      reads.push(path);
      return store.has(path) ? (store.get(path) as string) : null;
    },
    async writeText(path: string, text: string): Promise<void> {
      const idx = path.lastIndexOf("/");
      if (idx > 0) {
        const folder = path.slice(0, idx);
        if (!folders.has(folder)) {
          throw new Error(`io error: no such folder ${folder}`);
        }
      }
      writes.push({ path, text });
      store.set(path, text);
    },
    async list(_dir: string): Promise<string[]> {
      return [...names];
    },
  };
  return { fs, reads, writes };
}

test("filters log files, counts levels, and writes the summary", async () => {
  const { fs, reads, writes } = fakeFs(
    {
      "logs/a.log": "2024-01-02T00:00:00Z DEBUG d\n2024-01-02T23:59:59Z WARN w\n",
      "logs/b.log": "2024-01-02T03:04:05Z INFO started\n2024-01-02T03:04:06Z ERROR bad thing\n",
      "logs/readme.md": "2024-01-02T03:04:05Z INFO ignored",
      "logs/app.log.bak": "2024-01-02T03:04:05Z INFO ignored",
    },
    ["readme.md", "b.log", "app.log.bak", "a.log"],
  );
  const summary = await summarizeLogs(fs, "logs", "logs/summary.json");
  assert.deepEqual(summary, {
    files: 2,
    entries: 4,
    skipped: 0,
    debug: 1,
    info: 1,
    warn: 1,
    error: 1,
  });
  assert.deepEqual(reads, ["logs/a.log", "logs/b.log"]);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].path, "logs/summary.json");
  assert.equal(
    writes[0].text,
    "{\"files\":2,\"entries\":4,\"skipped\":0,\"levels\":{\"debug\":1,\"info\":1,\"warn\":1,\"error\":1}}\n",
  );
});

test("ignores a trailing newline and treats blank lines as skipped", async () => {
  const { fs } = fakeFs(
    {
      "logs/empty.log": "",
      "logs/tail.log": "2024-01-02T03:04:05Z INFO ok\n\n",
      "logs/one.log": "2024-01-02T03:04:05Z WARN single",
    },
    ["one.log", "tail.log", "empty.log"],
  );
  const summary = await summarizeLogs(fs, "logs", "logs/summary.json");
  assert.deepEqual(summary, {
    files: 3,
    entries: 2,
    skipped: 1,
    debug: 0,
    info: 1,
    warn: 1,
    error: 0,
  });
});

test("rejects malformed timestamps", async () => {
  const lines = [
    "2024-01-02T03:04:06 INFO no-z",
    "2024-13-02T03:04:06Z INFO bad-month",
    "2024-00-02T03:04:06Z INFO month-00",
    "2024-01-32T03:04:06Z INFO bad-day",
    "2024-01-00T03:04:06Z INFO day-00",
    "2024-01-02T24:04:06Z INFO bad-hour",
    "2024-01-02T03:60:06Z INFO bad-min",
    "2024-01-02T03:04:60Z INFO bad-sec",
    "2024-01-02X03:04:06Z INFO bad-sep",
    "2024-01-02T03:04:6Z INFO short-sec",
    "2024-01-02 03:04:06Z INFO bad-t",
    "2024-01-01T00:00:00Z INFO min",
    "9999-12-31T23:59:59Z ERROR max",
  ];
  const { fs } = fakeFs({ "logs/time.log": lines.join("\n") + "\n" }, ["time.log"]);
  const summary = await summarizeLogs(fs, "logs", "logs/summary.json");
  assert.deepEqual(summary, {
    files: 1,
    entries: 2,
    skipped: 11,
    debug: 0,
    info: 1,
    warn: 0,
    error: 1,
  });
});

test("rejects malformed level and message fields", async () => {
  const lines = [
    "2024-01-02T03:04:05Z INFO",
    "2024-01-02T03:04:05Z INFO ",
    "2024-01-02T03:04:05Z TRACE msg",
    "2024-01-02T03:04:05Z info msg",
    "2024-01-02T03:04:05Z  INFO msg",
    " 2024-01-02T03:04:05Z INFO msg",
    "2024-01-02T03:04:05Z INFO  two spaces",
    "2024-01-02T03:04:05Z WARN msg with  spaces ",
    "2024-01-02T03:04:05Z DEBUG x",
  ];
  const { fs } = fakeFs({ "logs/fields.log": lines.join("\n") + "\n" }, ["fields.log"]);
  const summary = await summarizeLogs(fs, "logs", "logs/summary.json");
  assert.deepEqual(summary, {
    files: 1,
    entries: 3,
    skipped: 6,
    debug: 1,
    info: 1,
    warn: 1,
    error: 0,
  });
});

test("treats CRLF lines and empty lines as skipped", async () => {
  const text =
    "2024-01-02T03:04:05Z INFO crlf\r\n" +
    "2024-01-02T03:04:05Z INFO lf\n" +
    "\n" +
    "2024-01-02T03:04:05Z INFO next";
  const { fs } = fakeFs({ "logs/crlf.log": text }, ["crlf.log"]);
  const summary = await summarizeLogs(fs, "logs", "logs/summary.json");
  assert.deepEqual(summary, {
    files: 1,
    entries: 2,
    skipped: 2,
    debug: 0,
    info: 2,
    warn: 0,
    error: 0,
  });
});

test("reads kept files in sorted order and ignores other extensions", async () => {
  const { fs, reads } = fakeFs(
    {
      "logs/A.log": "2024-01-02T03:04:05Z INFO a\n",
      "logs/b.log": "2024-01-02T03:04:05Z WARN b\n",
      "logs/z.log": "2024-01-02T03:04:05Z ERROR c\n",
      "logs/a.LOG": "2024-01-02T03:04:05Z INFO ignored\n",
      "logs/x.lst": "ignored\n",
    },
    ["z.log", "b.log", "x.lst", "a.LOG", "A.log"],
  );
  const summary = await summarizeLogs(fs, "logs", "logs/summary.json");
  assert.deepEqual(reads, ["logs/A.log", "logs/b.log", "logs/z.log"]);
  assert.deepEqual(summary, {
    files: 3,
    entries: 3,
    skipped: 0,
    debug: 0,
    info: 1,
    warn: 1,
    error: 1,
  });
});

test("fails with no log files and writes nothing", async () => {
  const first = fakeFs(
    { "logs/readme.md": "x", "logs/notes.txt": "y" },
    ["readme.md", "notes.txt"],
  );
  await assert.rejects(summarizeLogs(first.fs, "logs", "logs/summary.json"), {
    message: "no log files",
  });
  assert.deepEqual(first.reads, []);
  assert.deepEqual(first.writes, []);

  const second = fakeFs({}, []);
  await assert.rejects(summarizeLogs(second.fs, "logs", "logs/summary.json"), {
    message: "no log files",
  });
  assert.deepEqual(second.writes, []);
});

test("fails on a missing listed file and writes nothing", async () => {
  const { fs, reads, writes } = fakeFs(
    { "logs/a.log": "2024-01-02T03:04:05Z INFO ok\n" },
    ["missing.log", "a.log"],
  );
  await assert.rejects(summarizeLogs(fs, "logs", "logs/summary.json"), {
    message: "missing file",
  });
  assert.deepEqual(reads, ["logs/a.log", "logs/missing.log"]);
  assert.deepEqual(writes, []);
});

test("fails when the output folder is missing", async () => {
  const { fs, writes } = fakeFs(
    { "logs/a.log": "2024-01-02T03:04:05Z INFO ok\n" },
    ["a.log"],
  );
  await assert.rejects(summarizeLogs(fs, "logs", "missing/summary.json"), {
    message: "io error: no such folder missing",
  });
  assert.deepEqual(writes, []);
});

test("writes zero level counts when no entries are valid", async () => {
  const { fs, writes } = fakeFs(
    { "logs/only.log": "junk\n\nnot a log line\n" },
    ["only.log"],
  );
  const summary = await summarizeLogs(fs, "logs", "logs/summary.json");
  assert.deepEqual(summary, {
    files: 1,
    entries: 0,
    skipped: 3,
    debug: 0,
    info: 0,
    warn: 0,
    error: 0,
  });
  assert.equal(writes.length, 1);
  assert.equal(
    writes[0].text,
    "{\"files\":1,\"entries\":0,\"skipped\":3,\"levels\":{\"debug\":0,\"info\":0,\"warn\":0,\"error\":0}}\n",
  );
});
