# Check endpoint health

Implement this type and function:

```kriv
type ProbeResult = { url: String, ok: Bool, status: Int }

fn check_endpoints(urls: [String]) -> [ProbeResult] needs { http }
```

Rules:
- For each URL in `urls`, in input order, send exactly one request with method `"GET"`, that URL, headers `{ "accept": "text/plain" }`, and body `null`.
- Use the built-in `HttpRequest` type and `http.request`:
  `http.request(HttpRequest { method: "GET", url: url, headers: headers, body: null })` returns `HttpResponse { status, body }`.
- A response is healthy when its status code is from 200 to 299 inclusive (`200 <= status < 300`). Any other status is unhealthy.
- Return one result per input URL, in the same order, with `url`, `ok`, and `status` from the response.
- A non-2xx status is not an error: return the result with `ok: false`.
- The response body is ignored.
- An empty `urls` list sends no requests and returns `[]`.
- Duplicate URLs in `urls` are probed separately and keep their positions.

## Kriv translation notes

- The TypeScript baseline passes an `Http` interface. Kriv v0 uses the `http` capability: `check_endpoints` declares `needs { http }` and calls `http.request`. Tests queue responses with `fake.http("GET", url, status, body)` and inspect `fake.requests()`.
- Request headers are a `Map<String>` with the key `"accept"` and value `"text/plain"`; `body` is `null`.
- `fake.http` queues responses per `(method, url)` and the last one repeats, so two queued responses for the same URL make the duplicate-URL probe test possible.
