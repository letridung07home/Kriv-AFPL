# Deep equality for JSON values

Implement `jsonDeepEqual(a: JsonValue, b: JsonValue): boolean` with:

```ts
export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };
```

Return `true` when the two JSON values are equal:
- Primitives compare by value. Numbers compare with `===` (so `1` and `1` are equal; `1` and `"1"` are not).
- Arrays are equal when they have the same length and equal elements in the same order.
- Objects are equal when they have the same set of own keys, in any order, and equal values for every key.
- Different kinds (for example an array and an object, or `null` and a boolean) are not equal.

Examples:
- `jsonDeepEqual({ a: 1, b: [true, null] }, { b: [true, null], a: 1 })` -> `true`
- `jsonDeepEqual([1, 2], [2, 1])` -> `false`
- `jsonDeepEqual({ a: 1 }, { a: 1, b: 2 })` -> `false`

The function is pure.
