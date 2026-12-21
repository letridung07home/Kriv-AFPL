# Seeded shuffle

Implement these functions and types:

```ts
export interface Rng {
  nextInt(maxExclusive: number): number;
}
export function seededShuffle(items: number[], rng: Rng): number[];
```

`rng.nextInt(n)` returns an integer in `[0, n)`.
Return a new array that shuffles `items` with this exact Fisher-Yates form:
1. Copy `items` into a new array `out`.
2. For `i` from `out.length - 1` down to `1`:
   - Call `j = rng.nextInt(i + 1)` (once per step, in this order).
   - Swap `out[i]` and `out[j]`.
3. Return `out`.

For an empty list or a one-element list, do not call `rng`. Do not change `items`.

Example: `items = [1, 2, 3]`, and `rng.nextInt` returns `0` on the first call and `0` on the second call:
- `i = 2`, `j = 0`: `[3, 2, 1]`
- `i = 1`, `j = 0`: `[2, 3, 1]`
So the result is `[2, 3, 1]` and the calls were `nextInt(3)`, `nextInt(2)`.
