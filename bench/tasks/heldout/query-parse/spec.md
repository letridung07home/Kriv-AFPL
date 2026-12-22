# Parse a query string

Implement `parseQuery(query: string): Record<string, string>`:

```ts
export function parseQuery(query: string): Record<string, string>;
```

Rules:
- If `query` starts with `?`, remove that one leading `?`.
- Split the rest on `&`. Skip empty segments.
- Split each segment at its first `=`. The text before it is the raw key; the text after it is the raw value. A segment with no `=` has an empty raw value.
- Decode raw keys and raw values with these rules, in one pass from left to right:
  - `+` becomes a space (`" "`).
  - `%` followed by two hexadecimal digits (`0`-`9`, `a`-`f`, `A`-`F`) decodes to the byte with that value. The byte must be a printable ASCII byte from `0x20` (space) to `0x7E` (`~`) inclusive. Any other value is invalid.
  - A `%` that is not followed by two hexadecimal digits is invalid.
  - Any other character is kept as written.
- An invalid escape in a key or a value throws `new Error("invalid encoding")`.
- When a decoded key appears again, the later value replaces the earlier value.
- Return a plain object with the decoded keys and values. An empty query returns `{}`.

Examples:
- `parseQuery("?a=1&b=two")` -> `{ a: "1", b: "two" }`
- `parseQuery("q=hello+world&tag=a%26b")` -> `{ q: "hello world", tag: "a&b" }`
- `parseQuery("flag&x=")` -> `{ flag: "", x: "" }`
- `parseQuery("a=1&a=2")` -> `{ a: "2" }`
- `parseQuery("a=%ZZ")` throws `Error("invalid encoding")`

The function is pure.
