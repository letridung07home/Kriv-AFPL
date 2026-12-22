# Conway's Game of Life step

Implement `fn next_generation(grid: [[Int]]) -> [[Int]]`.

Rules:
- `grid` is a rectangular matrix (`[[Int]]`) of `0` (dead) and `1` (live) cells. Rows may be empty, but every row must have the same length.
- If `grid` is empty (`[]`), return `[]`.
- If the rows have different lengths, or any cell is not `0` or `1`, fail with `"invalid grid"`.
- A cell's neighbours are the up to eight cells that touch it by a side or a corner. Cells outside the grid are dead.
- A live cell with 2 or 3 live neighbours stays live; otherwise it dies.
- A dead cell with exactly 3 live neighbours becomes live; otherwise it stays dead.
- Return a new matrix with the same shape; do not change `grid`.

The function is pure.

## Kriv translation notes

- The TypeScript tests use `assert.throws(..., { message: "invalid grid" })`; the Kriv tests use `expect_fail ..., "invalid grid"`.
- Kriv has no reference-identity operator. The input-array identity checks become mutation checks: after the call, mutating a cell of the result must not change the input.
