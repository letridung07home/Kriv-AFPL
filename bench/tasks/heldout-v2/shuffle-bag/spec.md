# Seven-bag random piece generator

Implement:

```ts
export interface Rng {
  nextInt(maxExclusive: number): number;
}
export function nextPieces(rng: Rng, count: number): string[];
```

`rng.nextInt(n)` returns an integer in `[0, n)`.

The seven piece names are `"I"`, `"J"`, `"L"`, `"O"`, `"S"`, `"T"`, and `"Z"`, in that fixed starting order.

Rules:
- Each new bag starts as the list `["I", "J", "L", "O", "S", "T", "Z"]`.
- Shuffle a new bag with this exact Fisher-Yates form:
  1. Start with the fixed list above.
  2. For `i` from `6` down to `1`:
     - Call `j = rng.nextInt(i + 1)` (once per step, in this order: `nextInt(7)`, `nextInt(6)`, `nextInt(5)`, `nextInt(4)`, `nextInt(3)`, `nextInt(2)`).
     - Swap the elements at positions `i` and `j`.
- Draw pieces from the front of the current bag, in list order, until `count` pieces are returned. When the current bag is empty and another piece is needed, shuffle a new bag (all 6 calls) even if only one piece is needed from it, then continue.
- For `count === 0`, return `[]` and do not call `rng`.
- For `count < 0`, throw `new Error("invalid count")` and do not call `rng`.
- Return a new array of `count` piece names.
- Do not use any other random source.

Example: with `count = 7` and `rng.nextInt` returning `0` on all six calls:
- `i = 6`, `j = 0`: `["Z", "J", "L", "O", "S", "T", "I"]`
- `i = 5`, `j = 0`: `["T", "J", "L", "O", "S", "Z", "I"]`
- `i = 4`, `j = 0`: `["S", "J", "L", "O", "T", "Z", "I"]`
- `i = 3`, `j = 0`: `["O", "J", "L", "S", "T", "Z", "I"]`
- `i = 2`, `j = 0`: `["L", "J", "O", "S", "T", "Z", "I"]`
- `i = 1`, `j = 0`: `["J", "L", "O", "S", "T", "Z", "I"]`
So the result is `["J", "L", "O", "S", "T", "Z", "I"]` and the calls were `7, 6, 5, 4, 3, 2`.

Example: with `count = 8` and all six calls returning `0` for each bag, the result is `["J", "L", "O", "S", "T", "Z", "I", "J"]`, with 12 calls: `7, 6, 5, 4, 3, 2` twice.
