# Apply a JSON patch

Implement `fn apply_patch(doc: Json, ops: [PatchOp]) -> PatchResult` with:

```kriv
type PatchOp = { op: String, path: String, from_path: String | Null, value: Json | Null }

type PatchResult = Ok { value: Json } | Err(String)
```

Apply `ops` in order to a deep copy of `doc`. The input `doc` and `ops` must not change. `Json` is the built-in JSON value type: `Json.Null`, `Json.Bool(b)`, `Json.Int(n)`, `Json.Str(s)`, `Json.Arr(list)`, `Json.Obj(map)`.

`PatchOp` fields:
- `op`: the operation name: `"add"`, `"remove"`, `"replace"`, `"copy"`, `"move"`, or an invalid string such as `"test"`.
- `path`: the destination pointer.
- `from_path`: the source pointer for `copy` and `move` (the JSON Patch `from` member). `null` means the op has no `from_path` field; a `String` means it is present.
- `value`: the value for `add` and `replace`. `null` means the op has no `value` field; a `Json` value means it is present. A present JSON null is `Json.Null`, not Kriv `null`.

## Pointers (RFC 6901 subset)
- `""` refers to the whole document (the root).
- Any other pointer must start with `/`. Split the pointer at `/` characters to get reference tokens.
- In a token, `~1` decodes to `/` and `~0` decodes to `~`. Any other use of `~` (such as `~2` or a trailing `~`) makes the pointer invalid.
- For arrays, a token is `0`, a positive decimal integer without leading zeros, or `-`.
- `-` means "append" and is valid only as the last token of the destination `path` of `add`, `copy`, or `move`. Anywhere else it is an invalid pointer.
- For objects, the decoded token is the key.

## Operations
- `add`: sets an object member (insert or replace); for arrays inserts before the index, or appends for `-`; on the root, replaces the whole document. Requires a present `value` field (even `Json.Null`). An array index greater than the array length is an error.
- `remove`: removes an existing object member or array element. Root is not allowed.
- `replace`: replaces an existing object member, array element, or the root. Requires a present `value` field.
- `copy`: requires a present `from_path`. Reads the value at `from_path` (root allowed), deep-copies it, and adds it at `path` using the `add` rules.
- `move`: requires a present `from_path`. It is an error when the tokens of `from_path` are a proper prefix of the tokens of `path`. Otherwise remove the value at `from_path`, then add the removed value at `path` using the `add` rules (the `path` is resolved after the removal).

## Error handling
Check in this order for each operation, and stop at the first failing operation:
1. `op` must be `add`, `remove`, `replace`, `copy`, or `move`; otherwise return `PatchResult.Err("invalid operation")`.
2. Required fields: `add` and `replace` need a present `value` (`op.value != null`); `copy` and `move` need a present `from_path` (`op.from_path != null`); otherwise `Err("invalid operation")`.
3. Parse `path`; for `copy` and `move` parse `from_path` too. Bad syntax returns `Err("invalid pointer")`.
4. For `move`, a proper-prefix `from_path` returns `Err("move into child")`.
5. Resolve `from_path` for `copy` and `move`; a missing target returns `Err("not found")`.
6. Apply the operation:
   - Walking through a value that is not an object or array as required, or a missing object key or array element for `remove`/`replace`/`from_path`, returns `Err("not found")`.
   - An array index greater than the length for `add` (or for the destination of `copy`/`move`) returns `Err("index out of range")`.
   - Removing the root returns `Err("invalid operation")`.

On success, return `PatchResult.Ok { value: final_doc }` with the final document.

Examples:
- `Json.Obj({ "a": Json.Int(1), "b": Json.Obj({ "c": Json.Int(2) }) })` with add `/b/d` = `Json.Int(3)`, replace `/a` = `Json.Int(5)`, remove `/b/c` -> `PatchResult.Ok { value: Json.Obj({ "a": Json.Int(5), "b": Json.Obj({ "d": Json.Int(3) }) }) }`
- `Json.Obj({ "arr": Json.Arr([Json.Int(1), Json.Int(2), Json.Int(3)]) })` with remove `/arr/0` -> `PatchResult.Ok { value: Json.Obj({ "arr": Json.Arr([Json.Int(2), Json.Int(3)]) }) }`
- A JSON object key `"a/b"` is addressed as `/a~1b`; `"m~n"` is `/m~0n`.
- `copy` from `/a` to `/b` makes `/b` an independent deep copy.

The function is pure.

## Kriv translation notes

- `from` is a reserved keyword in Kriv (used by `import ... from`), so the `PatchOp` field is named `from_path`. It carries the JSON Patch `from` member.
- The TypeScript optional fields `from?: string` and `value?: JsonValue` become explicit nullable fields `from_path: String | Null` and `value: Json | Null`, with `null` meaning "absent". A present JSON null is `Json.Null`.
- `Json` replaces the TypeScript `JsonValue` type; JSON objects and arrays are `Json.Obj(map)` and `Json.Arr(list)`. Results are `PatchResult.Ok { value }` and `PatchResult.Err(error)`.
- Wrong-typed `op`, `path` or `from` cases cannot be written in the typed `PatchOp` and do not occur in the dev tests.
- Every `PatchOp` literal gives all four fields (`from_path: null` and/or `value: null` where the TypeScript case omits a field).
