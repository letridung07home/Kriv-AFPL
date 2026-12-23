# Revalidate a cached HTTP resource

Implement this type and function:

```kriv
type ResourceResult = { changed: Bool, etag: String, payload: String }

fn revalidate_resource(url: String, cached_etag: String | Null) -> ResourceResult needs { http }
```

Rules:
- Send exactly one request with method `"GET"`, the given `url`, and body `null`.
- Always set header `"accept"` to `"application/json"`. When `cached_etag` is not `null`, also set header `"if-none-match"` to `cached_etag`. When `cached_etag` is `null`, omit `"if-none-match"`. An empty string `""` is not `null`: it is sent as the header value.
- Decide from the response status first, before inspecting the body:
  - `304`: if `cached_etag == null`, fail with `"unexpected 304"`. Otherwise return `ResourceResult { changed: false, etag: cached_etag, payload: "" }`. Ignore the response body, even when it is not valid JSON.
  - `404`: fail with `"not found"`.
  - `200`: parse the body (see below).
  - Any other status: fail with `"unexpected status: " + str.from_int(status)`, for example `"unexpected status: 500"`.
- For status `200`, the body must be a JSON object (not an array, string, number, boolean, or null). It must have an `"etag"` field whose value is a non-empty JSON string, and a `"payload"` field whose value is a JSON string (the payload string may be empty). Extra fields are allowed and ignored. If the body is not valid JSON or any of these rules fails, fail with `"invalid response"`. Otherwise return `ResourceResult { changed: true, etag, payload }`.
- Use `json.parse` from the stdlib to parse the body.
- Never send more than one request per call.

Example: with `cached_etag = "v1"`, a `200` response with body `{"etag":"v2","payload":"hello"}` returns `ResourceResult { changed: true, etag: "v2", payload: "hello" }` and sends headers `{ "accept": "application/json", "if-none-match": "v1" }`.

## Kriv translation notes

- The TypeScript baseline passes an `Http` interface. Kriv v0 uses the `http` capability: `revalidate_resource` declares `needs { http }` and calls `http.request(HttpRequest { method: "GET", url: url, headers: headers, body: null })`.
- Request headers are a `Map<String>` with the key `"accept"` and, when a cached etag is present, the key `"if-none-match"`.
- Tests queue responses with `fake.http("GET", url, status, body)` and inspect `fake.requests()`. `json.parse` returns `Json | Null`; match on `Json.Obj` and `Json.Str` to validate the body.
