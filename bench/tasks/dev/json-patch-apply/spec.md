# Apply a JSON patch

Implement `applyPatch(doc: JsonValue, ops: PatchOp[]): PatchResult` with:

```ts
export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export interface PatchOp {
  op: string;
  path: string;
  from?: string;
  value?: JsonValue;
}

export type PatchResult =
  | { ok: true; value: JsonValue }
  | { ok: false; error: string };

export function applyPatch(doc: JsonValue, ops: PatchOp[]): PatchResult;
```

Apply `ops` in order to a deep copy of `doc`. The input `doc` and `ops` must not change.

## Pointers (RFC 6901 subset)
- `""` refers to the whole document (the root).
- Any other pointer must start with `/`. Split the pointer at `/` characters to get reference tokens.
- In a token, `~1` decodes to `/` and `~0` decodes to `~`. Any other use of `~` (such as `~2` or a trailing `~`) makes the pointer invalid.
- For arrays, a token is `0`, a positive decimal integer without leading zeros, or `-`.
- `-` means "append" and is valid only as the last token of the destination `path` of `add`, `copy`, or `move`. Anywhere else it is an invalid pointer.
- For objects, the decoded token is the key.

## Operations
- `add`: sets an object member (insert or replace); for arrays inserts before the index, or appends for `-`; on the root, replaces the whole document. Requires a `value` field (even `null`). An array index greater than the array length is an error.
- `remove`: removes an existing object member or array element. Root is not allowed.
- `replace`: replaces an existing object member, array element, or the root. Requires a `value` field.
- `copy`: requires `from`. Reads the value at `from` (root allowed), deep-copies it, and adds it at `path` using the `add` rules.
- `move`: requires `from`. It is an error when the tokens of `from` are a proper prefix of the tokens of `path`. Otherwise remove the value at `from`, then add the removed value at `path` using the `add` rules (the `path` is resolved after the removal).

## Error handling
Check in this order for each operation:
1. `op` must be `add`, `remove`, `replace`, `copy`, or `move`; otherwise return error `"invalid operation"`.
2. Required fields: `add` and `replace` need the `value` field; `copy` and `move` need a string `from`; otherwise `"invalid operation"`.
3. Parse `path`; for `copy` and `move` parse `from` too. Bad syntax returns `"invalid pointer"`.
4. For `move`, a proper-prefix `from` returns `"move into child"`.
5. Resolve `from` for `copy` and `move`; a missing target returns `"not found"`.
6. Apply the operation:
   - Walking through a value that is not an object or array as required, or a missing object key or array element for `remove`/`replace`/`from`, returns `"not found"`.
   - An array index greater than the length for `add` (or for the destination of `copy`/`move`) returns `"index out of range"`.
   - Removing the root returns `"invalid operation"`.

Stop at the first failing operation and return `{ ok: false, error }` with the reason string above. On success, return `{ ok: true, value }` with the final document.

Examples:
- `{ a: 1, b: { c: 2 } }` with add `/b/d` = 3, replace `/a` = 5, remove `/b/c` -> `{ a: 5, b: { d: 3 } }`
- `{ arr: [1, 2, 3] }` with remove `/arr/0` -> `{ arr: [2, 3] }`
- `"a/b"` key is addressed as `/a~1b`; `"m~n"` is `/m~0n`.
- `copy` from `/a` to `/b` makes `/b` an independent deep copy.

The function is pure.
