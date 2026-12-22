# Fetch a user over HTTP

Implement this type and function:

```kriv
type User = { id: String, name: String, email: String }

fn fetch_user(id: String) -> User | Null needs { http }
```

Rules:
- Send exactly one HTTP request: method `"GET"`, URL `https://api.example.test/users/<id>` (the id is inserted as-is), headers `{ "accept": "application/json" }`, and `body: null`.
- Status 200: parse the body as JSON. If parsing fails, or the value is not a JSON object with string fields `id`, `name`, and `email`, fail with `"invalid user response"`. Otherwise return a new `User { id, name, email }` and ignore extra fields.
- Status 404: return `null` (ignore the body).
- Any other status: fail with `"http " + str.from_int(status)` (for example `"http 500"`).

Use `http.request(HttpRequest { method: "GET", url: ..., headers: ..., body: null }) -> HttpResponse { status, body }`; the only capability is `needs { http }`. JSON values use the built-in `Json` type: objects are `Json.Obj`, strings `Json.Str`.

## Kriv translation notes

- The TypeScript baseline passes an `Http` interface. The Kriv version calls `http.request` with `needs { http }`; tests queue responses with `fake.http(method, url, status, body)` and inspect `fake.requests()`.
- `User | Null` narrows after `if user == null { fail ... }`; tests check `expect user == null` for 404 responses.
