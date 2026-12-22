import { test } from "node:test";
import assert from "node:assert/strict";
import { buildNotesIndex } from "../src/solution.ts";
import type { FileSystem } from "../src/solution.ts";

function fakeFs(files: Record<string, string>, names: string[]) {
  const store = new Map<string, string>(Object.entries(files));
  const folders = new Set<string>(["notes"]);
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

test("indexes only txt files sorted by name", async () => {
  const { fs, reads, writes } = fakeFs(
    {
      "notes/a.txt": "one\n",
      "notes/b.txt": "",
      "notes/c.txtx": "x",
      "notes/readme.md": "#",
    },
    ["b.txt", "readme.md", "a.md", "c.txtx", "a.txt"],
  );
  const entries = await buildNotesIndex(fs, "notes", "notes/index.txt");
  assert.deepEqual(entries, [
    { name: "a.txt", lines: 1 },
    { name: "b.txt", lines: 0 },
  ]);
  assert.deepEqual(reads, ["notes/a.txt", "notes/b.txt"]);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].path, "notes/index.txt");
  assert.equal(writes[0].text, "a.txt 1\nb.txt 0\n");
});

test("counts lines with and without trailing newline", async () => {
  const files = {
    "notes/blank.txt": "one\n\n",
    "notes/crlf.txt": "a\r\nb\r\n",
    "notes/empty.txt": "",
    "notes/one-nl.txt": "one\n",
    "notes/one.txt": "one",
    "notes/two.txt": "one\ntwo",
  };
  const { fs } = fakeFs(files, [
    "two.txt",
    "empty.txt",
    "blank.txt",
    "crlf.txt",
    "one.txt",
    "one-nl.txt",
  ]);
  const entries = await buildNotesIndex(fs, "notes", "notes/index.txt");
  assert.deepEqual(entries, [
    { name: "blank.txt", lines: 2 },
    { name: "crlf.txt", lines: 2 },
    { name: "empty.txt", lines: 0 },
    { name: "one-nl.txt", lines: 1 },
    { name: "one.txt", lines: 1 },
    { name: "two.txt", lines: 2 },
  ]);
});

test("writes one line per file and a trailing newline", async () => {
  const { fs, writes } = fakeFs(
    { "notes/a.txt": "x\n", "notes/b.txt": "y\nz" },
    ["b.txt", "a.txt"],
  );
  const entries = await buildNotesIndex(fs, "notes", "notes/index.txt");
  assert.deepEqual(entries, [
    { name: "a.txt", lines: 1 },
    { name: "b.txt", lines: 2 },
  ]);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].text, "a.txt 1\nb.txt 2\n");
});

test("writes an empty output for no txt files", async () => {
  const { fs, reads, writes } = fakeFs({ "notes/readme.md": "x" }, ["readme.md", "sub"]);
  const entries = await buildNotesIndex(fs, "notes", "notes/index.txt");
  assert.deepEqual(entries, []);
  assert.deepEqual(reads, []);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].path, "notes/index.txt");
  assert.equal(writes[0].text, "");
});

test("returns entries in sorted order", async () => {
  const { fs } = fakeFs(
    { "notes/a.txt": "", "notes/m.txt": "", "notes/z.txt": "" },
    ["z.txt", "m.txt", "a.txt"],
  );
  const entries = await buildNotesIndex(fs, "notes", "notes/index.txt");
  assert.deepEqual(
    entries.map((e) => e.name),
    ["a.txt", "m.txt", "z.txt"],
  );
  assert.deepEqual(entries, [
    { name: "a.txt", lines: 0 },
    { name: "m.txt", lines: 0 },
    { name: "z.txt", lines: 0 },
  ]);
});

test("fails when the output folder is missing", async () => {
  const { fs, writes } = fakeFs({ "notes/a.txt": "x\n" }, ["a.txt"]);
  await assert.rejects(buildNotesIndex(fs, "notes", "missing/index.txt"), {
    message: "io error: no such folder missing",
  });
  assert.deepEqual(writes, []);
});

test("fails when a listed file cannot be read", async () => {
  const { fs, reads, writes } = fakeFs({ "notes/a.txt": "x\n" }, ["missing.txt", "a.txt"]);
  await assert.rejects(buildNotesIndex(fs, "notes", "notes/index.txt"), {
    message: "file missing",
  });
  assert.deepEqual(reads, ["notes/a.txt", "notes/missing.txt"]);
  assert.deepEqual(writes, []);
});
