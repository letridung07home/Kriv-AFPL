# Create an order over HTTP

Implement these functions and types:

```ts
export interface HttpRequest {
  method: string;
  url: string;
  headers: Record<string, string>;
  body: string | null;
}
export interface HttpResponse {
  status: number;
  body: string;
}
export interface Http {
  request(req: HttpRequest): Promise<HttpResponse>;
}
export interface OrderLine {
  sku: string;
  qty: number;
}
export type CreateOrderResult =
  | { ok: true; orderId: string }
  | { ok: false; errors: string[] };

export async function createOrder(http: Http, lines: OrderLine[]): Promise<CreateOrderResult>;
```

Rules:
- Send exactly one request: method `"POST"`, URL `https://api.example.test/orders`, headers `{ "content-type": "application/json", "accept": "application/json" }`, and a JSON body for `{ lines }` (the given array; an empty array is allowed).
- Status 201: parse the body as JSON. It must be an object with a string field `orderId`. Return `{ ok: true, orderId }` and ignore extra fields. Invalid JSON or wrong shape throws `new Error("invalid order response")`.
- Status 422: parse the body as JSON. It must be an object with a field `errors` that is an array of strings. Return `{ ok: false, errors }` with a new array of those strings. Invalid JSON or wrong shape throws `new Error("invalid error response")`.
- Any other status throws `new Error("http " + status)`.

The network is reached only through the `Http` argument. The function is async.
