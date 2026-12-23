# Choose the best non-overlapping intervals

Implement this type and function:

```kriv
type Interval = { id: String, start: Int, end: Int, weight: Int }

fn schedule_intervals(intervals: [Interval]) -> [String]
```

Rules:
- Each interval is the half-open range `[start, end)` with a positive `weight` and a non-empty `id`.
- Check intervals in input order. For each interval:
  - If `id` is empty, or `end <= start`, or `weight <= 0`, fail with `"invalid interval"`.
  - If an earlier interval has the same `id`, fail with `"duplicate id"`.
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

## Kriv translation notes

- `Int` only holds integer values, so Kriv needs no non-integer check for `start`, `end`, or `weight`; the TypeScript tests use only integers in both languages.
- String `<` comparison in Kriv uses scalar order; all test ids are ASCII, so it matches the TypeScript string order.
- `List.sort()` sorts `[String]` in place, which gives the ascending id lists for the tie-break and the returned list.
