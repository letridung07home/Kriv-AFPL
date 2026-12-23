# Choose the best non-overlapping intervals

Implement this interface and function:

```ts
export interface Interval {
  id: string;
  start: number;
  end: number;
  weight: number;
}

export function scheduleIntervals(intervals: Interval[]): string[];
```

Rules:
- Each interval is the half-open range `[start, end)` with a positive `weight` and a non-empty `id`.
- Check intervals in input order. For each interval:
  - If `id` is empty, or `start`, `end`, or `weight` is not an integer, or `end <= start`, or `weight <= 0`, throw `new Error("invalid interval")`.
  - If an earlier interval has the same `id`, throw `new Error("duplicate id")`.
- Two intervals overlap when they share a time value: `[1, 4)` and `[4, 7)` touch at 4 and do not overlap; `[1, 4)` and `[3, 6)` overlap.
- Choose a subset of the intervals with no overlapping pair that maximizes the sum of weights.
- Break ties in this order:
  1. Larger total weight wins.
  2. If weights are equal, fewer selected intervals wins.
  3. If weight and count are equal, compare the selected ids sorted ascending, element by element. At the first different id, the smaller id (string order) wins.
- Return the selected ids sorted in ascending string order. The input order does not matter.
- `intervals = []` returns `[]`.
- The function is pure.

Examples:
- `a: [1, 4), weight 3; b: [0, 2), weight 2; c: [3, 6), weight 4; d: [4, 7), weight 5` -> `["a", "d"]` (weight 8; `a` and `d` touch at 4).
- `a: [0, 10), weight 10; b: [0, 4), weight 5; c: [4, 8), weight 5; d: [8, 12), weight 5` -> `["b", "c", "d"]` (weight 15).
- `a: [0, 6), weight 5; b: [0, 2), weight 2; c: [2, 4), weight 3` -> `["a"]` (`a` has weight 5 with one interval; `b` + `c` has weight 5 with two).
