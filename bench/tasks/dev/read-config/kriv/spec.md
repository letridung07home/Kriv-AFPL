# Read a config with defaults

Implement this type and function:

```kriv
type Config = { host: String, port: Int, debug: Bool }

fn read_config(path: String) -> Config needs { fs }
```

Defaults: `Config { host: "localhost", port: 8080, debug: false }`.

Rules:
- Call `fs.read_text(path)`. If it returns `null`, return a new defaults `Config`.
- Otherwise parse the text as JSON with `json.parse`. The value must be a JSON object (`Json.Obj`; not JSON null, not an array, not a primitive). A parse failure (`null`) or a non-object fails with `"invalid config"`.
- Fields present in the object override the defaults. Absent fields keep the default. Unknown fields are ignored.
- When present: `host` must be `Json.Str`, `port` must be `Json.Int` from 1 to 65535 inclusive, and `debug` must be `Json.Bool`. Any other value, including JSON null, fails with `"invalid config"`.
- Return a new `Config` with only `host`, `port`, and `debug`.

Use `fs.read_text(path) -> String | Null` with `needs { fs }`. JSON values use the built-in `Json` type: `Json.Obj(Map<Json>)`, `Json.Str`, `Json.Int`, `Json.Bool`, `Json.Null`, `Json.Arr`.

## Kriv translation notes

- The TypeScript baseline passes a `FileSystem` interface. The Kriv version calls `fs.read_text` with `needs { fs }`; tests write files with `fake.file` using the relative path `"etc/kriv/config.json"` (instead of `"/etc/kriv/config.json"`).
- A JSON number that is not an integer (for example `80.5`) makes `json.parse` return `null` in Kriv, which fails with `"invalid config"`; the test case keeps the same expectation.
- The Kriv fake file system has no read-call log, so the check that the path was read once is dropped. The object-identity check ("a second call returns a new object") becomes a mutation check: changing the second result's `host` must not change the first result. `Config` has only the three declared fields, so no extra-key check is needed.
