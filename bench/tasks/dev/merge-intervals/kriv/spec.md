# Merge intervals

Implement `fn merge_intervals(intervals: [[Int]]) -> [[Int]]` (pure).

Each interval is `[start, end]` with integer `start <= end`. Input order is arbitrary.
- Merge all overlapping or touching intervals. Two intervals touch when the next one starts at or before the current end (`next.start <= current.end`).
- Do not merge intervals with a gap (`next.start > current.end`).
- Return the merged intervals sorted by `start` ascending.
- Each output interval is a fresh `[start, end]` list.
- If `intervals` is empty, return `[]`.
- If any interval has `start > end`, fail with `"invalid interval"`.
- Do not change the input list or its inner lists.

Examples:
- `[[1, 3], [2, 6], [8, 10], [15, 18]]` -> `[[1, 6], [8, 10], [15, 18]]`
- `[[1, 4], [4, 5]]` -> `[[1, 5]]`
- `[[5, 7], [1, 2], [3, 4]]` -> `[[1, 2], [3, 4], [5, 7]]`
- `[[5, 7], [1, 3], [2, 4]]` -> `[[1, 4], [5, 7]]`

## Kriv translation notes

- An interval is a two-element `[Int]` list, so the parameter type is `[[Int]]`.
- The TypeScript `throw new Error("invalid interval")` becomes `fail "invalid interval"`; tests use `expect_fail`.
