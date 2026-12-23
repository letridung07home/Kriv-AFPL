import { test } from "node:test";
import assert from "node:assert/strict";
import { revalidateResource } from "../src/solution.ts";
import type { Http, HttpRequest, HttpResponse } from "../src/solution.ts";

function fakeHttp(responses: HttpResponse[]) {
  const requests: HttpRequest[] = [];
  let index = 0;
  const http: Http = {
    async request(req: HttpRequest): Promise<HttpResponse> {
      requests.push({
        method: req.method,
        url: req.url,
        headers: { ...req.headers },
        body: req.body,
      });
      if (index >= responses.length) throw new Error("unexpected request");
      const response = responses[index];
      index += 1;
      return { status: response.status, body: response.body };
    },
  };
  return { http, requests };
}

const URL_A = "https://api.example.test/items/42";

test("fetches a resource without a cached etag", async () => {
  const { http, requests } = fakeHttp([
    { status: 200, body: "{\"etag\":\"v1\",\"payload\":\"hello\"}" },
  ]);
  const result = await revalidateResource(http, URL_A, null);
  assert.deepEqual(result, { changed: true, etag: "v1", payload: "hello" });
  assert.equal(requests.length, 1);
  assert.equal(requests[0].method, "GET");
  assert.equal(requests[0].url, URL_A);
  assert.deepEqual(requests[0].headers, { accept: "application/json" });
  assert.equal(requests[0].body, null);
});

test("revalidates with the cached etag and handles 304", async () => {
  const { http, requests } = fakeHttp([{ status: 304, body: "not-json {" }]);
  const result = await revalidateResource(http, URL_A, "v1");
  assert.deepEqual(result, { changed: false, etag: "v1", payload: "" });
  assert.equal(requests.length, 1);
  assert.equal(requests[0].method, "GET");
  assert.equal(requests[0].url, URL_A);
  assert.deepEqual(requests[0].headers, {
    accept: "application/json",
    "if-none-match": "v1",
  });
  assert.equal(requests[0].body, null);
});

test("returns updated content when the etag changes", async () => {
  const { http, requests } = fakeHttp([
    { status: 200, body: "{\"etag\":\"v2\",\"payload\":\"new body\"}" },
  ]);
  const result = await revalidateResource(http, URL_A, "v1");
  assert.deepEqual(result, { changed: true, etag: "v2", payload: "new body" });
  assert.equal(requests.length, 1);
  assert.deepEqual(requests[0].headers, {
    accept: "application/json",
    "if-none-match": "v1",
  });
  assert.equal(requests[0].body, null);
});

test("accepts an empty payload and ignores extra fields", async () => {
  const first = fakeHttp([
    {
      status: 200,
      body: "{\"etag\":\"v1\",\"payload\":\"\",\"extra\":{\"nested\":true},\"count\":3}",
    },
  ]);
  assert.deepEqual(await revalidateResource(first.http, URL_A, null), {
    changed: true,
    etag: "v1",
    payload: "",
  });
  assert.deepEqual(first.requests[0].headers, { accept: "application/json" });

  const second = fakeHttp([
    { status: 200, body: "{\"payload\":\"p\",\"etag\":\"e\"}" },
  ]);
  assert.deepEqual(await revalidateResource(second.http, URL_A, "old"), {
    changed: true,
    etag: "e",
    payload: "p",
  });
  assert.deepEqual(second.requests[0].headers, {
    accept: "application/json",
    "if-none-match": "old",
  });
});

test("treats an empty cached etag as a real header value", async () => {
  const notModified = fakeHttp([{ status: 304, body: "" }]);
  assert.deepEqual(await revalidateResource(notModified.http, URL_A, ""), {
    changed: false,
    etag: "",
    payload: "",
  });
  assert.deepEqual(notModified.requests[0].headers, {
    accept: "application/json",
    "if-none-match": "",
  });

  const updated = fakeHttp([
    { status: 200, body: "{\"etag\":\"v9\",\"payload\":\"p\"}" },
  ]);
  assert.deepEqual(await revalidateResource(updated.http, URL_A, ""), {
    changed: true,
    etag: "v9",
    payload: "p",
  });
  assert.deepEqual(updated.requests[0].headers, {
    accept: "application/json",
    "if-none-match": "",
  });
});

test("rejects 304 without a cached etag", async () => {
  for (const body of ["{\"etag\":\"v1\",\"payload\":\"x\"}", ""]) {
    const { http, requests } = fakeHttp([{ status: 304, body }]);
    await assert.rejects(revalidateResource(http, URL_A, null), {
      message: "unexpected 304",
    });
    assert.equal(requests.length, 1);
  }
});

test("reports 404 and other statuses before parsing the body", async () => {
  const cases: { status: number; body: string; cached: string | null; message: string }[] = [
    { status: 404, body: "not json", cached: null, message: "not found" },
    { status: 404, body: "", cached: "v1", message: "not found" },
    { status: 500, body: "boom", cached: null, message: "unexpected status: 500" },
    {
      status: 201,
      body: "{\"etag\":\"v1\",\"payload\":\"x\"}",
      cached: null,
      message: "unexpected status: 201",
    },
    { status: 503, body: "", cached: "v1", message: "unexpected status: 503" },
  ];
  for (const item of cases) {
    const { http, requests } = fakeHttp([{ status: item.status, body: item.body }]);
    await assert.rejects(revalidateResource(http, URL_A, item.cached), {
      message: item.message,
    });
    assert.equal(requests.length, 1);
    assert.equal(requests[0].method, "GET");
    assert.equal(requests[0].body, null);
  }
});

test("rejects malformed JSON and invalid resource objects", async () => {
  const bodies = [
    "",
    "not json",
    "[1,2]",
    "null",
    "\"text\"",
    "42",
    "{\"etag\":1,\"payload\":\"x\"}",
    "{\"etag\":\"v1\",\"payload\":null}",
    "{\"etag\":\"v1\",\"payload\":5}",
    "{\"etag\":\"v1\",\"payload\":true}",
    "{\"etag\":\"v1\"}",
    "{\"payload\":\"x\"}",
    "{\"etag\":\"\",\"payload\":\"x\"}",
    "{\"etag\":null,\"payload\":\"x\"}",
  ];
  for (const body of bodies) {
    const { http, requests } = fakeHttp([{ status: 200, body }]);
    await assert.rejects(revalidateResource(http, URL_A, null), {
      message: "invalid response",
    });
    assert.equal(requests.length, 1);
  }
});

test("decodes escaped strings in etag and payload", async () => {
  const body =
    "{\"etag\":\"W/\\\"abc\\\"\",\"payload\":\"line1\\nline2\\t\\\"q\\\" \\\\ end café\"}";
  const { http } = fakeHttp([{ status: 200, body }]);
  const result = await revalidateResource(http, URL_A, null);
  assert.deepEqual(result, {
    changed: true,
    etag: "W/\"abc\"",
    payload: "line1\nline2\t\"q\" \\ end café",
  });
});

test("sends exactly one request per call", async () => {
  const { http, requests } = fakeHttp([
    { status: 200, body: "{\"etag\":\"v1\",\"payload\":\"a\"}" },
    { status: 304, body: "" },
  ]);
  const first = await revalidateResource(http, URL_A, null);
  const second = await revalidateResource(http, URL_A, "v1");
  assert.deepEqual(first, { changed: true, etag: "v1", payload: "a" });
  assert.deepEqual(second, { changed: false, etag: "v1", payload: "" });
  assert.equal(requests.length, 2);
  assert.deepEqual(requests[0].headers, { accept: "application/json" });
  assert.deepEqual(requests[1].headers, {
    accept: "application/json",
    "if-none-match": "v1",
  });
});
