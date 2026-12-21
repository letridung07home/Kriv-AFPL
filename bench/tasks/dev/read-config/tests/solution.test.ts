import { test } from "node:test";
import assert from "node:assert/strict";
import { readConfig } from "../src/solution.ts";
import type { FileSystem } from "../src/solution.ts";

function fakeFs(files: Record<string, string>) {
  const store = new Map<string, string>(Object.entries(files));
  const reads: string[] = [];
  const writes: { path: string; text: string }[] = [];
  const fs: FileSystem = {
    async readText(path: string): Promise<string | null> {
      reads.push(path);
      return store.has(path) ? (store.get(path) as string) : null;
    },
    async writeText(path: string, text: string): Promise<void> {
      writes.push({ path, text });
      store.set(path, text);
    },
  };
  return { fs, reads, writes };
}

const CONFIG_PATH = "/etc/kriv/config.json";

test("returns defaults when the file is missing", async () => {
  const { fs, reads } = fakeFs({});
  const config = await readConfig(fs, CONFIG_PATH);
  assert.deepEqual(config, { host: "localhost", port: 8080, debug: false });
  assert.deepEqual(reads, [CONFIG_PATH]);
  const second = await readConfig(fs, CONFIG_PATH);
  assert.notEqual(second, config);
});

test("overrides only the present fields", async () => {
  const { fs } = fakeFs({ [CONFIG_PATH]: JSON.stringify({ port: 9000 }) });
  assert.deepEqual(await readConfig(fs, CONFIG_PATH), {
    host: "localhost",
    port: 9000,
    debug: false,
  });
  const { fs: fs2 } = fakeFs({ [CONFIG_PATH]: JSON.stringify({ host: "db", debug: true }) });
  assert.deepEqual(await readConfig(fs2, CONFIG_PATH), {
    host: "db",
    port: 8080,
    debug: true,
  });
});

test("ignores unknown fields and returns only known keys", async () => {
  const { fs } = fakeFs({
    [CONFIG_PATH]: JSON.stringify({
      host: "db",
      port: 1,
      debug: true,
      extra: [1, 2],
      nested: { a: 1 },
    }),
  });
  const config = await readConfig(fs, CONFIG_PATH);
  assert.deepEqual(config, { host: "db", port: 1, debug: true });
  assert.deepEqual(Object.keys(config), ["host", "port", "debug"]);
});

test("accepts port boundaries and empty objects", async () => {
  const { fs: upper } = fakeFs({ [CONFIG_PATH]: '{"port":65535}' });
  assert.equal((await readConfig(upper, CONFIG_PATH)).port, 65535);
  const { fs: lower } = fakeFs({ [CONFIG_PATH]: '{"port":1}' });
  assert.equal((await readConfig(lower, CONFIG_PATH)).port, 1);
  const { fs: empty } = fakeFs({ [CONFIG_PATH]: "{}" });
  assert.deepEqual(await readConfig(empty, CONFIG_PATH), {
    host: "localhost",
    port: 8080,
    debug: false,
  });
});

test("rejects invalid JSON and non-object values", async () => {
  for (const text of ["{", "", "null", "[]", '"text"', "42", "true"]) {
    const { fs } = fakeFs({ [CONFIG_PATH]: text });
    await assert.rejects(readConfig(fs, CONFIG_PATH), { message: "invalid config" }, text);
  }
});

test("rejects fields with wrong types or ranges", async () => {
  const bad = [
    { port: 0 },
    { port: 65536 },
    { port: 80.5 },
    { port: -1 },
    { port: "80" },
    { port: null },
    { host: 5 },
    { host: null },
    { debug: "true" },
    { debug: 1 },
    { debug: null },
  ];
  for (const fields of bad) {
    const { fs } = fakeFs({ [CONFIG_PATH]: JSON.stringify(fields) });
    await assert.rejects(
      readConfig(fs, CONFIG_PATH),
      { message: "invalid config" },
      JSON.stringify(fields),
    );
  }
});
