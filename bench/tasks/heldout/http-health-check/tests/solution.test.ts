import { test } from "node:test";
import assert from "node:assert/strict";
import { checkEndpoints } from "../src/solution.ts";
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

const A = "https://api.example.test/a";
const B = "https://api.example.test/b";
const C = "https://api.example.test/c";

test("reports healthy and unhealthy endpoints in order", async () => {
  const { http, requests } = fakeHttp({
    [A]: { status: 200, body: "up" },
    [B]: { status: 503, body: "down" },
    [C]: { status: 204, body: "" },
  });
  const results = await checkEndpoints(http, [A, B, C]);
  assert.deepEqual(results, [
    { url: A, ok: true, status: 200 },
    { url: B, ok: false, status: 503 },
    { url: C, ok: true, status: 204 },
  ]);
  assert.deepEqual(
    requests.map((r) => r.url),
    [A, B, C],
  );
});

test("sends a GET request for each URL with the accept header", async () => {
  const { http, requests } = fakeHttp({
    [A]: { status: 200, body: "ok" },
    [B]: { status: 404, body: "missing" },
  });
  await checkEndpoints(http, [A, B]);
  assert.equal(requests.length, 2);
  for (const [index, url] of [A, B].entries()) {
    const req = requests[index];
    assert.equal(req.method, "GET");
    assert.equal(req.url, url);
    assert.deepEqual(req.headers, { accept: "text/plain" });
    assert.equal(req.body, null);
  }
});

test("treats the 200 and 299 boundaries as healthy", async () => {
  const urls = [
    "https://api.example.test/199",
    "https://api.example.test/200",
    "https://api.example.test/299",
    "https://api.example.test/300",
  ];
  const { http } = fakeHttp({
    [urls[0]]: { status: 199, body: "" },
    [urls[1]]: { status: 200, body: "" },
    [urls[2]]: { status: 299, body: "" },
    [urls[3]]: { status: 300, body: "" },
  });
  const results = await checkEndpoints(http, urls);
  assert.deepEqual(
    results.map((r) => [r.status, r.ok]),
    [
      [199, false],
      [200, true],
      [299, true],
      [300, false],
    ],
  );
});

test("handles an empty URL list without requests", async () => {
  const { http, requests } = fakeHttp({});
  assert.deepEqual(await checkEndpoints(http, []), []);
  assert.equal(requests.length, 0);
});

test("keeps duplicate URLs as separate probes", async () => {
  const { http, requests } = fakeHttp({
    [A]: [
      { status: 200, body: "first" },
      { status: 500, body: "second" },
    ],
  });
  const results = await checkEndpoints(http, [A, A]);
  assert.deepEqual(results, [
    { url: A, ok: true, status: 200 },
    { url: A, ok: false, status: 500 },
  ]);
  assert.equal(requests.length, 2);
  assert.deepEqual(
    requests.map((r) => r.url),
    [A, A],
  );
});
