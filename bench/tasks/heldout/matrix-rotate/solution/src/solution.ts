export function rotateRight(matrix: number[][]): number[][] {
  if (matrix.length === 0) {
    return [];
  }
  const rows = matrix.length;
  const cols = matrix[0].length;
  for (const row of matrix) {
    if (row.length !== cols) {
      throw new Error("invalid matrix");
    }
  }
  if (cols === 0) {
    return [];
  }
  const out: number[][] = [];
  for (let c = 0; c < cols; c += 1) {
    const row: number[] = [];
    for (let k = 0; k < rows; k += 1) {
      row.push(matrix[rows - 1 - k][c]);
    }
    out.push(row);
  }
  return out;
}
