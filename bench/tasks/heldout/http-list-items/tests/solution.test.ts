import { test } from "node:test";
import assert from "node:assert/strict";
import { fetchAllItems } from "../src/solution.ts";
import type { Http, HttpRequest, HttpResponse } from "../src/solution.ts";

function fakeHttp(routes: Record<string, HttpResponse | HttpResponse[]>) {
  const requests: HttpRequest[] = [];
  const queues = new Map<string, HttpResponse[]>();
  for (const [url, value] of Object.entries(routes)) {
    queues.set(url, Array.isArray(value) ? [...value] : [value]);
  }
  const http: Http = {
    async request(req: HttpRequest): Promise<HttpResponse> {
      requests.push({
        method: req.method,
        url: req.url,
        headers: { ...req.headers },
        body: req.body,
      });
      const queue = queues.get(req.url);
      if (!queue || queue.length === 0) throw new Error(`no route for ${req.url}`);
      const response = queue.length > 1 ? (queue.shift() as HttpResponse) : queue[0];
      return { status: response.status, body: response.body };
    },
  };
  return { http, requests };
}

const START = "https://api.example.test/items?page=1";
const NEXT = "https://api.example.test/items?page=2";

test("fetches a single page", async () => {
  const body = JSON.stringify({
    items: [
      { id: "a1", name: "Alpha", extra: true },
      { id: "b2", name: "Beta" },
    ],
    next: null,
  });
  const { http, requests } = fakeHttp({ [START]: { status: 200, body } });
  const items = await fetchAllItems(http, START);
  assert.deepEqual(items, [
    { id: "a1", name: "Alpha" },
    { id: "b2", name: "Beta" },
  ]);
  assert.equal(requests.length, 1);
  assert.equal(requests[0].url, START);
});

test("follows next links and keeps item order", async () => {
  const first = JSON.stringify({
    items: [{ id: "i1", name: "One" }],
    next: NEXT,
  });
  const second = JSON.stringify({
    items: [
      { id: "i2", name: "Two" },
      { id: "i3", name: "Three" },
    ],
    next: null,
  });
  const { http, requests } = fakeHttp({
    [START]: { status: 200, body: first },
    [NEXT]: { status: 200, body: second },
  });
  const items = await fetchAllItems(http, START);
  assert.deepEqual(items, [
    { id: "i1", name: "One" },
    { id: "i2", name: "Two" },
    { id: "i3", name: "Three" },
  ]);
  assert.deepEqual(
    requests.map((r) => r.url),
    [START, NEXT],
  );
});

test("sends the accept header on every request", async () => {
  const first = JSON.stringify({ items: [{ id: "i1", name: "One" }], next: NEXT });
  const second = JSON.stringify({ items: [], next: null });
  const { http, requests } = fakeHttp({
    [START]: { status: 200, body: first },
    [NEXT]: { status: 200, body: second },
  });
  await fetchAllItems(http, START);
  assert.equal(requests.length, 2);
  assert.equal(requests[0].url, START);
  assert.equal(requests[1].url, NEXT);
  for (const req of requests) {
    assert.equal(req.method, "GET");
    assert.deepEqual(req.headers, { accept: "application/json" });
    assert.equal(req.body, null);
  }
});

test("rejects non-200 responses", async () => {
  for (const status of [201, 204, 404, 500]) {
    const { http, requests } = fakeHttp({
      [START]: { status, body: JSON.stringify({ items: [], next: null }) },
    });
    await assert.rejects(
      fetchAllItems(http, START),
      { message: `http ${status}` },
      String(status),
    );
    assert.equal(requests.length, 1, String(status));
  }
});

test("rejects invalid JSON or page shapes", async () => {
  const bodies = [
    "not json",
    "null",
    "[]",
    "{}",
    JSON.stringify({ items: [], next: 7 }),
    JSON.stringify({ items: "x", next: null }),
    JSON.stringify({ items: [null], next: null }),
    JSON.stringify({ items: [{ id: 1, name: "x" }], next: null }),
    JSON.stringify({ items: [{ id: "a" }], next: null }),
    JSON.stringify({ items: [{ id: "a", name: null }], next: null }),
    JSON.stringify({ next: null }),
    JSON.stringify({ items: [] }),
  ];
  const { http, requests } = fakeHttp({
    [START]: bodies.map((body) => ({ status: 200, body })),
  });
  for (const body of bodies) {
    await assert.rejects(fetchAllItems(http, START), { message: "invalid page" }, body);
  }
  assert.equal(requests.length, bodies.length);
});

test("rejects an empty next URL", async () => {
  const { http, requests } = fakeHttp({
    [START]: { status: 200, body: JSON.stringify({ items: [], next: "" }) },
  });
  await assert.rejects(fetchAllItems(http, START), { message: "invalid page" });
  assert.equal(requests.length, 1);
});

test("allows exactly 100 pages", async () => {
  const pages: HttpResponse[] = [];
  for (let i = 1; i <= 100; i += 1) {
    pages.push({
      status: 200,
      body: JSON.stringify({
        items: [{ id: `p${i}`, name: "Page" }],
        next: i === 100 ? null : START,
      }),
    });
  }
  const { http, requests } = fakeHttp({ [START]: pages });
  const items = await fetchAllItems(http, START);
  assert.equal(items.length, 100);
  assert.equal(items[0].id, "p1");
  assert.equal(items[99].id, "p100");
  assert.equal(requests.length, 100);
});

test("rejects a 101st page", async () => {
  const pages: HttpResponse[] = [];
  for (let i = 1; i <= 101; i += 1) {
    pages.push({
      status: 200,
      body: JSON.stringify({
        items: [{ id: `p${i}`, name: "Page" }],
        next: i === 101 ? null : START,
      }),
    });
  }
  const { http, requests } = fakeHttp({ [START]: pages });
  await assert.rejects(fetchAllItems(http, START), { message: "too many pages" });
  assert.equal(requests.length, 100);
});
