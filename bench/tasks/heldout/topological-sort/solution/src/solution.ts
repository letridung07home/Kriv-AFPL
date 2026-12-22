export interface Edge {
  fromNode: number;
  toNode: number;
}

export function topoSort(n: number, edges: Edge[]): number[] | null {
  if (!Number.isInteger(n) || n < 0) {
    throw new Error("invalid n");
  }
  const depends: boolean[][] = [];
  const indegree: number[] = [];
  for (let i = 0; i < n; i += 1) {
    depends.push(new Array<boolean>(n).fill(false));
    indegree.push(0);
  }
  for (const edge of edges) {
    if (
      !Number.isInteger(edge.fromNode) ||
      !Number.isInteger(edge.toNode) ||
      edge.fromNode < 0 ||
      edge.fromNode >= n ||
      edge.toNode < 0 ||
      edge.toNode >= n
    ) {
      throw new Error("invalid edge");
    }
    if (!depends[edge.fromNode][edge.toNode]) {
      depends[edge.fromNode][edge.toNode] = true;
      indegree[edge.toNode] += 1;
    }
  }
  const used: boolean[] = new Array<boolean>(n).fill(false);
  const order: number[] = [];
  for (let step = 0; step < n; step += 1) {
    let pick = -1;
    for (let v = 0; v < n; v += 1) {
      if (!used[v] && indegree[v] === 0) {
        pick = v;
        break;
      }
    }
    if (pick === -1) {
      return null;
    }
    used[pick] = true;
    order.push(pick);
    for (let w = 0; w < n; w += 1) {
      if (depends[pick][w]) {
        indegree[w] -= 1;
      }
    }
  }
  return order;
}
