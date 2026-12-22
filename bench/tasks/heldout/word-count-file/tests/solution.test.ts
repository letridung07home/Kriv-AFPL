import { test } from "node:test";
import assert from "node:assert/strict";
import { writeWordCounts } from "../src/solution.ts";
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

const INPUT = "/logs/words.txt";
const OUTPUT = "/logs/counts.txt";

test("counts words case-insensitively and writes sorted lines", async () => {
  const { fs, writes } = fakeFs({ [INPUT]: "Hello, hello WORLD!\n" });
  const counts = await writeWordCounts(fs, INPUT, OUTPUT);
  assert.deepEqual(counts, { hello: 2, world: 1 });
  assert.deepEqual(Object.keys(counts), ["hello", "world"]);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].path, OUTPUT);
  assert.equal(writes[0].text, "hello: 2\nworld: 1\n");
});

test("uses letters and digits as word characters", async () => {
  const { fs, writes } = fakeFs({ [INPUT]: "abc-def a1 b2 A1 abc.def\n" });
  const counts = await writeWordCounts(fs, INPUT, OUTPUT);
  assert.deepEqual(counts, { a1: 2, abc: 2, b2: 1, def: 2 });
  assert.deepEqual(Object.keys(counts), ["a1", "abc", "b2", "def"]);
  assert.equal(writes[0].text, "a1: 2\nabc: 2\nb2: 1\ndef: 2\n");
});

test("handles empty input and writes an empty file", async () => {
  const { fs, writes } = fakeFs({ [INPUT]: "   \n\t\r\n" });
  const counts = await writeWordCounts(fs, INPUT, OUTPUT);
  assert.deepEqual(counts, {});
  assert.deepEqual(Object.keys(counts), []);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].text, "");
  const second = await writeWordCounts(fs, INPUT, OUTPUT);
  assert.deepEqual(second, {});
  assert.equal(writes.length, 2);
  assert.equal(writes[1].text, "");
});

test("writes sorted keys and returns them in order", async () => {
  const { fs, writes } = fakeFs({ [INPUT]: "b a b c a b" });
  const counts = await writeWordCounts(fs, INPUT, OUTPUT);
  assert.deepEqual(counts, { a: 2, b: 3, c: 1 });
  assert.deepEqual(Object.keys(counts), ["a", "b", "c"]);
  assert.equal(writes[0].text, "a: 2\nb: 3\nc: 1\n");
});

test("rejects a missing input without writing", async () => {
  const { fs, writes } = fakeFs({});
  await assert.rejects(writeWordCounts(fs, INPUT, OUTPUT), { message: "file not found" });
  assert.deepEqual(writes, []);
});
