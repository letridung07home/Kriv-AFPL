# Create an order over HTTP

Implement these types and function:

```kriv
type OrderLine = { sku: String, qty: Int }

type CreateOrderResult = Ok { order_id: String } | Err { errors: [String] }

fn create_order(lines: [OrderLine]) -> CreateOrderResult needs { http }
```

Rules:
- Send exactly one HTTP request: method `"POST"`, URL `https://api.example.test/orders`, headers `{ "content-type": "application/json", "accept": "application/json" }`, and a JSON body for `{ "lines": [ { "sku": <sku>, "qty": <qty> }, ... ] }` (the given array; an empty array is allowed).
- Status 201: parse the body as JSON. It must be a JSON object with a string field `orderId`. Return `CreateOrderResult.Ok { order_id }` (the struct field is `order_id`) and ignore extra fields. Invalid JSON or wrong shape fails with `"invalid order response"`.
- Status 422: parse the body as JSON. It must be a JSON object with a field `errors` that is an array of strings. Return `CreateOrderResult.Err { errors }` with a new list of those strings. Invalid JSON or wrong shape fails with `"invalid error response"`.
- Any other status fails with `"http " + str.from_int(status)`.

Use `http.request(HttpRequest { method: "POST", url: ..., headers: ..., body: ... }) -> HttpResponse { status, body }`; the only capability is `needs { http }`. Build JSON values with `Json.Obj`, `Json.Arr`, `Json.Str`, `Json.Int`; JSON null is `Json.Null`. Use `json.stringify(doc, 0)` for the request body, or another form that is valid JSON with the same value.

## Kriv translation notes

- The TypeScript baseline passes an `Http` interface. The Kriv version calls `http.request` with `needs { http }`; tests queue responses with `fake.http(method, url, status, body)` and inspect `fake.requests()`.
- `CreateOrderResult` is a tagged union: `CreateOrderResult.Ok { order_id }` and `CreateOrderResult.Err { errors }`. The JSON field `orderId` keeps its name; the Kriv struct field is `order_id`. Build lines with struct literals: `OrderLine { sku: "A", qty: 2 }`.
