# Validate JSON values against a mini schema

Implement `validateSchema(schema: unknown, value: unknown): string[]`.

The function validates a JSON value against a small JSON Schema subset. It is pure. A JSON value is one of: `null`, a boolean, an integer number, a string, an array of JSON values, or an object whose values are JSON values. Only integer numbers are used in this task; a number is an integer when it has no fractional part.

## Schema shape

- A schema must be a JSON object (not `null`, not an array, not a primitive). Otherwise throw `new Error("invalid schema")`.
- The whole schema tree is checked before the value is checked. Any malformed supported keyword anywhere in the tree, including in subschemas that the value never reaches, throws `new Error("invalid schema")`.
- Supported keywords and their shapes:
  - `type`: either one string or a non-empty array of distinct strings. Every string must be one of `"object"`, `"array"`, `"string"`, `"integer"`, `"number"`, `"boolean"`, `"null"`. An empty array, a duplicate entry, an entry that is not a string, or an unknown name is invalid.
  - `enum`: an array of JSON values (any length, including empty). Any other value is invalid.
  - `required`: an array of distinct strings. Any other value is invalid.
  - `properties`: an object whose every value is a valid schema. Any other value is invalid.
  - `additionalProperties`: a boolean or a valid schema. Any other value is invalid.
  - `items`: a valid schema. Any other value is invalid.
  - `minItems`, `maxItems`, `minLength`, `maxLength`, `minProperties`, `maxProperties`: non-negative integers. Any other value is invalid.
  - `minimum`, `maximum`: integers (negative allowed). Any other value is invalid.
  - `uniqueItems`: a boolean. Any other value is invalid.
-Unknown keywords are ignored, including their values.

## Error strings and pointer

- Each violation produces one string.
- Every value position has a JSON pointer. The root pointer is the empty string. A child object key adds `"/" + key` and a child array index adds `"/" + index` (decimal, no leading zeros except `"0"`). Keys in this task contain no `/` or `~`, so no escaping is used.
- An error at the root is just the message, for example `expected object`.
- An error at a nested position is `<pointer>: <message>`, for example `/user/email: string too short`.
- Return `[]` when the value is valid; otherwise return all errors in the exact order below.

## Type matching

- `"null"` matches `null`; `"boolean"` matches a boolean; `"string"` matches a string; `"array"` matches an array; `"object"` matches an object.
- `"integer"` matches an integer number. `"number"` matches any integer number here (Kriv has only `Int`, so both names match `Json.Int`).
- If `type` is a single string and the value does not match, emit `expected <type>`.
- If `type` is an array and the value matches none of its entries, emit one error `expected <t1> or <t2>` (the entries joined with `" or "` in the order they appear in the schema).

## Node-local checks and order

Checks at one value position run in this order:

1. `type` (if present).
2. `enum` (if present): if no enum element is deeply equal to the value, emit `enum mismatch`.
3. Kind-specific checks for the actual value:
   - If the value is an object:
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
   - If the value is an array:
     1. `minItems` (if present): if the array has fewer elements, emit `too few items`.
     2. `maxItems` (if present): if the array has more elements, emit `too many items`.
     3. `uniqueItems` (if present and `true`): if any two elements are deeply equal, emit one `items not unique` error (never more than one).
     4. `items` (if present): validate every element in index order against the items schema at the child pointer.
   - If the value is a string:
     1. `minLength` (if present): if its Unicode scalar count is smaller, emit `string too short`.
     2. `maxLength` (if present): if its Unicode scalar count is larger, emit `string too long`.
   - If the value is an integer:
     1. `minimum` (if present): if the value is smaller, emit `below minimum`.
     2. `maximum` (if present): if the value is larger, emit `above maximum`.
4. Checks that do not apply to the actual value's kind are skipped, even when `type` failed. For example, `minLength` never applies to a number, and `required` never applies to an array.

Deep equality for `enum` and `uniqueItems`:

- `null`, booleans, integers and strings compare by value and kind (`1` and `"1"` are different; `true` and `1` are different).
- Arrays are equal when they have the same length and equal elements in the same order.
- Objects are equal when they have the same set of keys, in any order, and equal values for every key.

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

The function is pure.
