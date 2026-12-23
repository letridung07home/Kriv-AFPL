# Revalidate a cached HTTP resource

Implement these types and function:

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
export interface ResourceResult {
  changed: boolean;
  etag: string;
  payload: string;
}
export async function revalidateResource(
  http: Http,
  url: string,
  cachedEtag: string | null,
): Promise<ResourceResult>;
```

Rules:
- Send exactly one request: method `"GET"`, the given `url`, and body `null`.
- Always set header `"accept"` to `"application/json"`. When `cachedEtag` is not `null`, also set header `"if-none-match"` to `cachedEtag`. When `cachedEtag` is `null`, omit `"if-none-match"`. An empty string `""` is not `null`: it is sent as the header value.
- Decide from the response status first, before inspecting the body:
  - `304`: if `cachedEtag === null`, throw `new Error("unexpected 304")`. Otherwise return `{ changed: false, etag: cachedEtag, payload: "" }`. Ignore the response body, even when it is not valid JSON.
  - `404`: throw `new Error("not found")`.
  - `200`: parse the body (see below).
  - Any other status: throw `new Error("unexpected status: " + status)`, for example `"unexpected status: 500"`.
- For status `200`, the body must be a JSON object (not an array, string, number, boolean, or null). It must have an `"etag"` field whose value is a non-empty JSON string, and a `"payload"` field whose value is a JSON string (the payload string may be empty). Extra fields are allowed and ignored. If the body is not valid JSON or any of these rules fails, throw `new Error("invalid response")`. Otherwise return `{ changed: true, etag, payload }`.
- JSON strings decode normal JSON escapes (`\"`, `\\`, `\n`, `\t`, and so on).
- Never send more than one request per call.
- The network is reached only through the `Http` argument. The function is async.

Example: with `cachedEtag = "v1"`, a `200` response with body `{"etag":"v2","payload":"hello"}` returns `{ changed: true, etag: "v2", payload: "hello" }` and sends headers `{ accept: "application/json", "if-none-match": "v1" }`.
