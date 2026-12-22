# Run a tiny SQL SELECT

Implement `fn query(rows: [Map<Json>], sql: String) -> [Map<Json>]` (pure).

A row is a `Map<Json>` whose keys are column names. Cell values are only `Json.Str(String)`, `Json.Int(Int)`, or `Json.Null`. A missing column reads as `Json.Null`. In SQL text, an integer literal is a `Json.Int` and a single-quoted string literal is a `Json.Str`.

## Grammar

Keywords are case-insensitive. Column names and string values are case-sensitive. Spaces separate tokens and are optional around punctuation.

```
SELECT <select-list> FROM t [WHERE <condition>] [ORDER BY <order-list>] [LIMIT <n> [OFFSET <m>]]
```

- `<select-list>` is `*` or a comma-separated list of column names. Output rows have exactly the selected columns, in that order (map insertion order). Duplicate names appear once (first position).
- `*` selects the table columns: the union of keys of ALL input rows (before filtering), ordered by first appearance while scanning `rows`. Every output row has every selected column, with `Json.Null` for a missing value.
- Column names match `[A-Za-z_][A-Za-z0-9_]*`. Keywords (`SELECT FROM WHERE AND ORDER BY ASC DESC LIMIT OFFSET`) are not column names.
- The table name must be `t` (exactly). Any other table name is invalid.
- `<condition>` is one or more comparisons joined by `AND`. A comparison is `<column> <op> <literal>` with `<op>` one of `=`, `!=`, `<`, `<=`, `>`, `>=`. A `<literal>` is an integer (optional leading `-`) or a single-quoted string. Strings have no escape sequences and may contain spaces.
- `<order-list>` is a comma-separated list of `<column> [ASC|DESC]` (ASC is the default).
- `<n>` and `<m>` are non-negative decimal integers. `OFFSET` requires `LIMIT`.
- Anything else, wrong clause order, a missing part, or trailing text fails with `"invalid query"`. Validate the query even when `rows` is empty.

## Evaluation

- Filter rows with the condition first.
- Comparisons with `Json.Null` (including a missing column) are always false, including `!=`.
- `=` and `!=` use strict equality: values of different JSON kinds are not equal (`Json.Int(1) = '1'` is false, and `Json.Int(1) != '1'` is true).
- `<`, `<=`, `>`, `>=` work only when both sides have the same kind (Int with Int, or String with String; strings compare by scalar order). Otherwise they are false.
- Sort after filtering, before limiting. Each ORDER BY key: `Json.Null` is smaller than any non-null value; Int values compare numerically; String values compare by scalar order; when kinds are mixed, Int sorts before String. Sorting is stable: rows that compare equal on all keys keep their input order. Keys are applied in order (first key is primary). DESC reverses the comparison for that key.
- Apply OFFSET, then LIMIT (`LIMIT 0` returns `[]`). Without ORDER BY, rows keep input order.
- Return new rows; do not change `rows` or its maps.

## Examples

Rows: `Ada/36/London`, `Bo/25/Paris`, `Cy/36/New York`, `Di/40/Paris` (`name/age/city`).
- `SELECT name, age FROM t WHERE age >= 36 ORDER BY age DESC, name ASC` -> `[{ "name": Json.Str("Di"), "age": Json.Int(40) }, { "name": Json.Str("Ada"), "age": Json.Int(36) }, { "name": Json.Str("Cy"), "age": Json.Int(36) }]`
- `select name from t where city = 'New York'` -> `[{ "name": Json.Str("Cy") }]`
- `SELECT name FROM t ORDER BY age DESC LIMIT 2` -> `[{ "name": Json.Str("Di") }, { "name": Json.Str("Ada") }]` (36 ties keep input order: Ada before Cy)

## Kriv translation notes

- The TypeScript `Row` object becomes `Map<Json>`; Kriv v0 has no type aliases. Cell values are only `Json.Str`, `Json.Int`, and `Json.Null`; a missing column reads as `Json.Null`.
- The TypeScript reference-identity check (`assert.notEqual(projected[0], people[0])`) becomes a mutation check: mutate the projected row and confirm the input row is unchanged.
- Strings compare by Kriv scalar order (the tests use ASCII).
