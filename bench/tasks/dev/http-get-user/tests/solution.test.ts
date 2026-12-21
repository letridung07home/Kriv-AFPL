import { test } from "node:test";
import assert from "node:assert/strict";
import { fetchUser } from "../src/solution.ts";
import type { Http, HttpRequest, HttpResponse } from "../src/solution.ts";

function fakeHttp(response: HttpResponse) {
  const requests: HttpRequest[] = [];
  const http: Http = {
    async request(req: HttpRequest): Promise<HttpResponse> {
      requests.push(req);
      return response;
    },
  };
  return { http, requests };
}

test("returns the user from a 200 response and sends the right request", async () => {
  const { http, requests } = fakeHttp({
    status: 200,
    body: JSON.stringify({
      id: "u1",
      name: "Ada",
      email: "ada@example.com",
      role: "admin",
    }),
  });
  const user = await fetchUser(http, "u1");
  assert.deepEqual(user, { id: "u1", name: "Ada", email: "ada@example.com" });
  assert.equal(requests.length, 1);
  assert.deepEqual(requests[0], {
    method: "GET",
    url: "https://api.example.test/users/u1",
    headers: { accept: "application/json" },
    body: null,
  });
});

test("inserts the id into the URL as-is", async () => {
  const { http, requests } = fakeHttp({ status: 404, body: "missing" });
  assert.equal(await fetchUser(http, "user-42"), null);
  assert.equal(requests.length, 1);
  assert.equal(requests[0].url, "https://api.example.test/users/user-42");
});

test("returns null for 404 and ignores the body", async () => {
  const { http } = fakeHttp({
    status: 404,
    body: JSON.stringify({ id: "x", name: "X", email: "x@y.co" }),
  });
  assert.equal(await fetchUser(http, "x"), null);
});

test("throws for other status codes even with a valid user body", async () => {
  const body = JSON.stringify({ id: "x", name: "X", email: "x@y.co" });
  for (const status of [201, 400, 500, 503]) {
    const { http } = fakeHttp({ status, body });
    await assert.rejects(fetchUser(http, "x"), { message: `http ${status}` });
  }
});

test("rejects a 200 response with invalid JSON", async () => {
  const { http } = fakeHttp({ status: 200, body: "not json" });
  await assert.rejects(fetchUser(http, "x"), { message: "invalid user response" });
});

test("rejects a 200 response with the wrong shape", async () => {
  const badBodies = [
    "null",
    "[]",
    "{}",
    JSON.stringify({ id: "x", name: "X" }),
    JSON.stringify({ id: 5, name: "X", email: "x@y.co" }),
    JSON.stringify({ id: "x", name: "X", email: null }),
    JSON.stringify({ id: "x", name: "X", email: "x@y.co", extra: [1, 2] }),
  ];
  for (const body of badBodies.slice(0, 6)) {
    const { http } = fakeHttp({ status: 200, body });
    await assert.rejects(fetchUser(http, "x"), { message: "invalid user response" }, body);
  }
  const { http } = fakeHttp({ status: 200, body: badBodies[6] });
  assert.deepEqual(await fetchUser(http, "x"), { id: "x", name: "X", email: "x@y.co" });
});
