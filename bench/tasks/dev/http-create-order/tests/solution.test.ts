import { test } from "node:test";
import assert from "node:assert/strict";
import { createOrder } from "../src/solution.ts";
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

test("creates an order and sends a JSON POST request", async () => {
  const { http, requests } = fakeHttp({
    status: 201,
    body: JSON.stringify({ orderId: "ord_1", status: "new" }),
  });
  const lines = [
    { sku: "A", qty: 2 },
    { sku: "B", qty: 1 },
  ];
  const result = await createOrder(http, lines);
  assert.deepEqual(result, { ok: true, orderId: "ord_1" });
  assert.equal(requests.length, 1);
  const req = requests[0];
  assert.equal(req.method, "POST");
  assert.equal(req.url, "https://api.example.test/orders");
  assert.deepEqual(req.headers, {
    "content-type": "application/json",
    accept: "application/json",
  });
  assert.equal(typeof req.body, "string");
  assert.deepEqual(JSON.parse(req.body ?? ""), { lines });
});

test("allows an empty lines array", async () => {
  const { http, requests } = fakeHttp({ status: 201, body: '{"orderId":"ord_2"}' });
  assert.deepEqual(await createOrder(http, []), { ok: true, orderId: "ord_2" });
  assert.deepEqual(JSON.parse(requests[0].body ?? ""), { lines: [] });
});

test("returns validation errors from a 422 response", async () => {
  const { http } = fakeHttp({
    status: 422,
    body: JSON.stringify({ errors: ["bad sku", "qty must be positive"], code: 42 }),
  });
  assert.deepEqual(await createOrder(http, [{ sku: "X", qty: 0 }]), {
    ok: false,
    errors: ["bad sku", "qty must be positive"],
  });
});

test("rejects a 201 response with invalid JSON or wrong shape", async () => {
  const bodies = [
    "not json",
    "null",
    "[]",
    "{}",
    JSON.stringify({ orderId: 7 }),
    JSON.stringify({ orderId: null }),
  ];
  for (const body of bodies) {
    const { http } = fakeHttp({ status: 201, body });
    await assert.rejects(createOrder(http, []), { message: "invalid order response" }, body);
  }
});

test("rejects a 422 response with invalid JSON or wrong shape", async () => {
  const bodies = [
    "not json",
    "null",
    "[]",
    "{}",
    JSON.stringify({ errors: "bad" }),
    JSON.stringify({ errors: [1, 2] }),
    JSON.stringify({ errors: ["ok", null] }),
  ];
  for (const body of bodies) {
    const { http } = fakeHttp({ status: 422, body });
    await assert.rejects(createOrder(http, []), { message: "invalid error response" }, body);
  }
});

test("throws for other status codes even with a valid body", async () => {
  for (const status of [200, 400, 500]) {
    const { http } = fakeHttp({ status, body: '{"orderId":"ord_x"}' });
    await assert.rejects(createOrder(http, []), { message: `http ${status}` });
  }
});
