# Run a tiny SQL SELECT

Implement `query(rows: Row[], sql: string): Row[]` with:

```ts
export type Row = { [key: string]: string | number | null };
export function query(rows: Row[], sql: string): Row[];
```

## Grammar
Keywords are case-insensitive. Column names and string values are case-sensitive. Spaces separate tokens and are optional around punctuation.

```
SELECT <select-list> FROM t [WHERE <condition>] [ORDER BY <order-list>] [LIMIT <n> [OFFSET <m>]]
```

- `<select-list>` is `*` or a comma-separated list of column names. Output rows have exactly the selected columns, in that order. Duplicate names appear once (first position).
- `*` selects the table columns: the union of keys of ALL input rows (before filtering), ordered by first appearance while scanning `rows`. Every output row has every selected column, with `null` for a missing value.
- Column names match `[A-Za-z_][A-Za-z0-9_]*`.
- The table name must be `t` (exactly). Any other table name is invalid.
- `<condition>` is one or more comparisons joined by `AND`. A comparison is `<column> <op> <literal>` with `<op>` one of `=`, `!=`, `<`, `<=`, `>`, `>=`. A `<literal>` is an integer (optional leading `-`) or a single-quoted string. Strings have no escape sequences and may contain spaces.
- `<order-list>` is a comma-separated list of `<column> [ASC|DESC]` (ASC is the default).
- `<n>` and `<m>` are non-negative decimal integers. `OFFSET` requires `LIMIT`.
- Anything else, wrong clause order, a missing part, or trailing text throws `new Error("invalid query")`. Validate the query even when `rows` is empty.

## Evaluation
- Filter rows with the condition first.
- Comparisons with `null` (including a missing column) are always false, including `!=`.
- `=` and `!=` use strict equality: values of different types are not equal (`1 = '1'` is false, `1 != '1'` is true).
- `<`, `<=`, `>`, `>=` work only when both sides have the same type (number with number, or string with string, comparing strings by code unit order). Otherwise they are false.
- Sort after filtering, before limiting. Each ORDER BY key: `null` is smaller than any non-null value; numbers compare numerically; strings compare by code unit order; when types are mixed, numbers sort before strings. Sorting is stable: rows that compare equal on all keys keep their input order. Keys are applied in order (first key is primary).
- Apply OFFSET, then LIMIT (`LIMIT 0` returns `[]`). Without ORDER BY, rows keep input order.
- Return new row objects; do not change `rows`.

## Examples
Rows: `Ada/36/London`, `Bo/25/Paris`, `Cy/36/New York`, `Di/40/Paris` (`name/age/city`).
- `SELECT name, age FROM t WHERE age >= 36 ORDER BY age DESC, name ASC` -> `[{ name: "Di", age: 40 }, { name: "Ada", age: 36 }, { name: "Cy", age: 36 }]`
- `select name from t where city = 'New York'` -> `[{ name: "Cy" }]`
- `SELECT name FROM t ORDER BY age DESC LIMIT 2` -> `[{ name: "Di" }, { name: "Ada" }]` (36 ties keep input order: Ada before Cy)

The function is pure.
