# Fetch all items from a paginated API

Implement this type and function:

```kriv
type Item = { id: String, name: String }

fn fetch_all_items(start_url: String) -> [Item] needs { http }
```

Rules:
- Start at `start_url`. For each page, send one request with method `"GET"`, the current page URL, headers `{ "accept": "application/json" }`, and body `null`.
- Use the built-in `HttpRequest` type and `http.request`:
  `http.request(HttpRequest { method: "GET", url: url, headers: headers, body: null })` returns `HttpResponse { status, body }`.
- A status other than 200 fails with `"http " + status` (for example `"http 404"`).
- Parse the response body with `json.parse`. Parse failure (`null`) and every wrong shape fail with `"invalid page"`. The parsed value must be a JSON object with these fields:
  - `items`: a JSON array of JSON objects. Each item object must have a `Json.Str` field `id` and a `Json.Str` field `name`; extra fields are ignored.
  - `next`: either `Json.Null` (this is the last page) or a `Json.Str` with a non-empty URL (the next page).
- Collect items in page order and item order. Follow `next` until it is `Json.Null`.
- Allow at most 100 pages. If `next` is still a URL after the 100th page, fail with `"too many pages"`.
- Return a new list of items with only `id` and `name`.

## Kriv translation notes

- The TypeScript baseline passes an `Http` interface. Kriv v0 uses the `http` capability: `fetch_all_items` declares `needs { http }` and calls `http.request`. Tests queue responses with `fake.http("GET", url, status, body)` and inspect `fake.requests()`.
- Request headers are a `Map<String>` with the key `"accept"` and value `"application/json"`; `body` is `null`.
- JSON `null` is `Json.Null` (a variant), not Kriv `null`; the pagination and field checks match on `Json.Null`, `Json.Str`, `Json.Arr` and `Json.Obj`.
- The 100-page tests keep the same URL with a self-link `next` URL. The "allows exactly 100 pages" test queues 100 responses on that URL, and the 100th response ends with JSON `null`; the "rejects a 101st page" test queues 101 responses, with a self-link `next` in the first 100 and JSON `null` in the 101st, then checks for "too many pages" after exactly 100 requests. An uncapped solution reads all 101 responses and fails the assertion.
