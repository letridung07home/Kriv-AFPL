# Validate JSON values against a mini schema

Implement `fn validate_schema(schema: Json, value: Json) -> [String]` (pure).

The function validates a JSON value against a small JSON Schema subset. `Json` is the built-in tagged union: `Json.Null`, `Json.Bool(Bool)`, `Json.Int(Int)`, `Json.Str(String)`, `Json.Arr([Json])`, `Json.Obj(Map<Json>)`.

## Schema shape

- A schema must be a `Json.Obj`. Otherwise fail with `"invalid schema"`.
- The whole schema tree is checked before the value is checked. Any malformed supported keyword anywhere in the tree, including in subschemas that the value never reaches, fails with `"invalid schema"`.
- Supported keywords and their shapes:
  - `type`: either one `Json.Str` or a non-empty `Json.Arr` of distinct `Json.Str` entries. Every string must be one of `"object"`, `"array"`, `"string"`, `"integer"`, `"number"`, `"boolean"`, `"null"`. An empty array, a duplicate entry, an entry that is not a string, or an unknown name is invalid.
  - `enum`: a `Json.Arr` of JSON values (any length, including empty). Any other value is invalid.
  - `required`: a `Json.Arr` of distinct `Json.Str` entries. Any other value is invalid.
  - `properties`: a `Json.Obj` whose every value is a valid schema. Any other value is invalid.
  - `additionalProperties`: a `Json.Bool` or a valid schema. Any other value is invalid.
  - `items`: a valid schema. Any other value is invalid.
  - `minItems`, `maxItems`, `minLength`, `maxLength`, `minProperties`, `maxProperties`: `Json.Int` values that are not negative. Any other value is invalid.
  - `minimum`, `maximum`: `Json.Int` values (negative allowed). Any other value is invalid.
  - `uniqueItems`: a `Json.Bool`. Any other value is invalid.
- Unknown keywords are ignored, including their values.

## Error strings and pointer

- Each violation produces one string.
- Every value position has a JSON pointer. The root pointer is the empty string. A child object key adds `"/" + key` and a child array index adds `"/" + index` (decimal, no leading zeros except `"0"`). Keys in this task contain no `/` or `~`, so no escaping is used.
- An error at the root is just the message, for example `expected object`.
- An error at a nested position is `<pointer>: <message>`, for example `/user/email: string too short`.
- Return `[]` when the value is valid; otherwise return all errors in the exact order below.

## Type matching

- `"null"` matches `Json.Null`; `"boolean"` matches `Json.Bool`; `"string"` matches `Json.Str`; `"array"` matches `Json.Arr`; `"object"` matches `Json.Obj`.
- Both `"integer"` and `"number"` match `Json.Int` (Kriv has only `Int`).
- If `type` is a single string and the value does not match, emit `expected <type>`.
- If `type` is an array and the value matches none of its entries, emit one error `expected <t1> or <t2>` (the entries joined with `" or "` in the order they appear in the schema).

## Node-local checks and order

Checks at one value position run in this order:

1. `type` (if present).
2. `enum` (if present): if no enum element is equal to the value, emit `enum mismatch`.
3. Kind-specific checks for the actual value:
   - If the value is a `Json.Obj`:
     1. `required` (if present): for each name in the schema array order, if the object lacks that key, emit `missing required property "<name>"` at the object's pointer.
     2. `minProperties` (if present): if the object has fewer keys, emit `too few properties`.
     3. `maxProperties` (if present): if the object has more keys, emit `too many properties`.
     4. Then recurse into the object's keys in sorted (scalar) key order. For each key:
        - If `properties` is present and has that key, validate the value against that property schema at the child pointer.
        - Otherwise, if `additionalProperties` is present:
          - `false`: emit `additional property "<key>"` at the child pointer.
          - `true`: no error.
          - a schema: validate the value against that schema at the child pointer.
        - Otherwise: no error.
   - If the value is a `Json.Arr`:
     1. `minItems` (if present): if the array has fewer elements, emit `too few items`.
     2. `maxItems` (if present): if the array has more elements, emit `too many items`.
     3. `uniqueItems` (if present and `true`): if any two elements are equal, emit one `items not unique` error (never more than one).
     4. `items` (if present): validate every element in index order against the items schema at the child pointer.
   - If the value is a `Json.Str`:
     1. `minLength` (if present): if its scalar count (`String.len`) is smaller, emit `string too short`.
     2. `maxLength` (if present): if its scalar count is larger, emit `string too long`.
   - If the value is a `Json.Int`:
     1. `minimum` (if present): if the value is smaller, emit `below minimum`.
     2. `maximum` (if present): if the value is larger, emit `above maximum`.
4. Checks that do not apply to the actual value's kind are skipped, even when `type` failed. For example, `minLength` never applies to a number, and `required` never applies to an array.

Equality for `enum` and `uniqueItems` is JSON structural equality: primitives compare by kind and value; arrays compare by length and element order; objects compare by key set (any order) and values. Kriv's `==` on `Json` has these rules.

## Examples

- Schema `{ "type": "string", "enum": ["red", "green"] }`:
  - value `5` -> `["expected string", "enum mismatch"]`
  - value `"blue"` -> `["enum mismatch"]`
  - value `"red"` -> `[]`
- Schema `{ "type": ["integer", "null"], "minimum": 10, "maximum": 20 }`:
  - value `null` -> `[]`
  - value `5` -> `["below minimum"]`
  - value `"15"` -> `["expected integer or null"]`
- Schema `{ "type": "object", "properties": { "id": { "type": "string" } }, "additionalProperties": { "type": "integer", "minimum": 0 } }`:
  - value `{ "id": "a", "x": 1, "y": -1, "z": "no" }` -> `["/y: below minimum", "/z: expected integer"]`

## Kriv translation notes

- The TypeScript signature takes `unknown`; Kriv uses the built-in `Json` union.
- TypeScript `"number"` matches any number and `"integer"` matches only integers; Kriv has only `Int`, so both names match `Json.Int` and non-integer cases are omitted.
- TypeScript `assertEquals`-style deep equality is written by hand; Kriv's structural `==` on `Json` already ignores object key order and compares arrays in order.
- The tests have the same names and cases as the TypeScript tests, using `Json` constructors instead of plain literals.
