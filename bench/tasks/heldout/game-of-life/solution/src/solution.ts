export function nextGeneration(grid: number[][]): number[][] {
  if (grid.length === 0) {
    return [];
  }
  const height = grid.length;
  const width = grid[0].length;
  for (const row of grid) {
    if (row.length !== width) {
      throw new Error("invalid grid");
    }
    for (const cell of row) {
      if (cell !== 0 && cell !== 1) {
        throw new Error("invalid grid");
      }
    }
  }
  const out: number[][] = [];
  for (let r = 0; r < height; r += 1) {
    const outRow: number[] = [];
    for (let c = 0; c < width; c += 1) {
      let neighbours = 0;
      for (let dr = -1; dr <= 1; dr += 1) {
        for (let dc = -1; dc <= 1; dc += 1) {
          if (dr === 0 && dc === 0) {
            continue;
          }
          const rr = r + dr;
          const cc = c + dc;
          if (rr >= 0 && rr < height && cc >= 0 && cc < width) {
            neighbours += grid[rr][cc];
          }
        }
      }
      const alive = grid[r][c] === 1;
      const nextAlive = alive ? neighbours === 2 || neighbours === 3 : neighbours === 3;
      outRow.push(nextAlive ? 1 : 0);
    }
    out.push(outRow);
  }
  return out;
}
