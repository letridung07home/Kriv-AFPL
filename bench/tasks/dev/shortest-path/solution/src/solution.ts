export interface Edge {
  from: string;
  to: string;
}

export function shortestPath(edges: Edge[], start: string, goal: string): number {
  if (start === goal) return 0;
  const adjacency = new Map<string, string[]>();
  for (const edge of edges) {
    const list = adjacency.get(edge.from);
    if (list) list.push(edge.to);
    else adjacency.set(edge.from, [edge.to]);
  }
  const distances = new Map<string, number>();
  distances.set(start, 0);
  const queue: string[] = [start];
  let head = 0;
  while (head < queue.length) {
    const node = queue[head];
    head += 1;
    const dist = distances.get(node) ?? 0;
    const neighbors = adjacency.get(node) ?? [];
    for (const next of neighbors) {
      if (distances.has(next)) continue;
      distances.set(next, dist + 1);
      if (next === goal) return dist + 1;
      queue.push(next);
    }
  }
  return -1;
}
