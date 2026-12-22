# Deep equality for JSON values

Implement `fn json_deep_equal(a: Json, b: Json) -> Bool` (pure).

`Json` is the built-in tagged union: `Json.Null`, `Json.Bool(Bool)`, `Json.Int(Int)`, `Json.Str(String)`, `Json.Arr([Json])`, `Json.Obj(Map<Json>)`.

Return `true` when the two JSON values are equal:
- Primitives compare by value. Numbers are `Json.Int`; `Json.Int(1)` and `Json.Str("1")` are not equal.
- Arrays are equal when they have the same length and equal elements in the same order.
- Objects are equal when they have the same set of keys, in any order, and equal values for every key.
- Different kinds (for example an array and an object, or `Json.Null` and `Json.Bool(false)`) are not equal.

Examples:
- `json_deep_equal(Json.Obj({ "a": Json.Int(1), "b": Json.Arr([Json.Bool(true), Json.Null]) }), Json.Obj({ "b": Json.Arr([Json.Bool(true), Json.Null]), "a": Json.Int(1) }))` -> `true`
- `json_deep_equal(Json.Arr([Json.Int(1), Json.Int(2)]), Json.Arr([Json.Int(2), Json.Int(1)]))` -> `false`
- `json_deep_equal(Json.Obj({ "a": Json.Int(1) }), Json.Obj({ "a": Json.Int(1), "b": Json.Int(2) }))` -> `false`

## Kriv translation notes

- The TypeScript `JsonValue` type maps to the built-in `Json`; JSON null is `Json.Null`.
- TypeScript numbers `1` and `1.0` compare equal; Kriv has only `Int`, so both are `Json.Int(1)` and that duplicate case is omitted.
- Kriv's structural `==` on `Json` already has exactly these rules (including map equality that ignores key order). A recursive `match` or `a == b` both pass the tests; the task is kept as written.
