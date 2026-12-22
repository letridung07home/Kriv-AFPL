export function nextGeneration(grid: number[][]): number[][] {
  if (grid.length === 0) {
    return [];
  }
  return grid.map((row) => row.map(() => 0));
}
