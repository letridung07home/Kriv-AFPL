# Rotate a matrix

Implement `rotate_right`:

```kriv
fn rotate_right(matrix: [[Int]]) -> [[Int]]
```

Rules:
- Return a new matrix that is `matrix` rotated 90 degrees clockwise.
- All rows must have the same length. If rows have different lengths, fail with `"invalid matrix"`.
- An empty matrix returns `[]`. A matrix whose rows have width 0 (for example `[[]]` or `[[], []]`) returns `[]`.
- For an input with `m` rows and `n` columns (`n > 0`), the result has `n` rows and `m` columns, with `result[row][col] = matrix[m - 1 - col][row]`.
- Do not change `matrix`; return new rows and new inner lists.

Examples:
- `rotate_right([[1, 2], [3, 4]])` -> `[[3, 1], [4, 2]]`
- `rotate_right([[1, 2, 3], [4, 5, 6]])` -> `[[4, 1], [5, 2], [6, 3]]`
- `rotate_right([[1, 2, 3]])` -> `[[1], [2], [3]]`
- `rotate_right([])` -> `[]`
- `rotate_right([[1, 2], [3]])` fails with `"invalid matrix"`

The function is pure.

## Kriv translation notes

- TypeScript `number[][]` is Kriv `[[Int]]`. Both return new inner lists, so changing a result cell must not change the input.
