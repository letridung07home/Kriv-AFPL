# Check endpoint health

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
export interface ProbeResult {
  url: string;
  ok: boolean;
  status: number;
}
export async function checkEndpoints(http: Http, urls: string[]): Promise<ProbeResult[]>;
```

Rules:
- For each URL in `urls`, in input order, send exactly one request: method `"GET"`, that URL, headers `{ "accept": "text/plain" }`, and body `null`.
- A response is healthy when its status code is from 200 to 299 inclusive (`200 <= status < 300`). Any other status is unhealthy.
- Return one result per input URL, in the same order, with `url`, `ok`, and `status` from the response.
- A non-2xx status is not an error: return the result with `ok: false`.
- The response body is ignored.
- An empty `urls` array sends no requests and returns `[]`.
- Duplicate URLs in `urls` are probed separately and keep their positions.
- The network is reached only through the `Http` argument. The function is async.
