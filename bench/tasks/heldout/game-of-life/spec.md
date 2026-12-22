# Conway's Game of Life step

Implement `nextGeneration(grid: number[][]): number[][]`.

Rules:
- `grid` is a rectangular matrix of `0` (dead) and `1` (live) cells. Rows may be empty, but every row must have the same length.
- If `grid` is empty (`[]`), return `[]`.
- If the rows have different lengths, or any cell is not `0` or `1`, throw `new Error("invalid grid")`.
- A cell's neighbours are the up to eight cells that touch it by a side or a corner. Cells outside the grid are dead.
- A live cell with 2 or 3 live neighbours stays live; otherwise it dies.
- A dead cell with exactly 3 live neighbours becomes live; otherwise it stays dead.
- Return a new matrix with the same shape; do not change `grid`.

The function is pure.
