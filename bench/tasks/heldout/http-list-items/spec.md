# Fetch all items from a paginated API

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
export interface Item {
  id: string;
  name: string;
}
export async function fetchAllItems(http: Http, startUrl: string): Promise<Item[]>;
```

Rules:
- Start at `startUrl`. For each page, send one request: method `"GET"`, the current page URL, headers `{ "accept": "application/json" }`, and body `null`.
- A status other than 200 throws `new Error("http " + status)`.
- Parse the response body as JSON. It must be an object with these fields:
  - `items`: an array of objects. Each item object must have a string `id` and a string `name`; extra fields are ignored.
  - `next`: either `null` (this is the last page) or a non-empty string (the URL of the next page).
- Invalid JSON, a wrong type, a missing field, or an empty `next` string throws `new Error("invalid page")`.
- Collect items in page order and item order. Follow `next` until it is `null`.
- Allow at most 100 pages. If `next` is still not `null` after the 100th page, throw `new Error("too many pages")`.
- Return a new array of items with only `id` and `name`.
- The network is reached only through the `Http` argument. The function is async.
