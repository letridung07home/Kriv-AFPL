export interface Edge {
  fromNode: number;
  toNode: number;
}

export function topoSort(n: number, edges: Edge[]): number[] | null {
  const out: number[] = [];
  for (let i = 0; i < n; i += 1) {
    out.push(i);
  }
  return out;
}
