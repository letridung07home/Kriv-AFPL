# Fetch a user over HTTP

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
export interface User {
  id: string;
  name: string;
  email: string;
}
export async function fetchUser(http: Http, id: string): Promise<User | null>;
```

Rules:
- Send exactly one request: method `"GET"`, URL `https://api.example.test/users/<id>` (the id is inserted as-is), headers `{ "accept": "application/json" }`, body `null`.
- Status 200: parse the body as JSON. If parsing fails, or the value is not an object with string fields `id`, `name`, and `email`, throw `new Error("invalid user response")`. Otherwise return a new object `{ id, name, email }` and ignore extra fields.
- Status 404: return `null`.
- Any other status: throw `new Error("http " + status)` (for example `Error("http 500")`).

The network is reached only through the `Http` argument. The function is async.
