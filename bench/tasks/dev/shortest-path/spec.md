# Shortest path length

Implement `shortestPath(edges: Edge[], start: string, goal: string): number` with:

```ts
export interface Edge {
  from: string;
  to: string;
}
```

The graph is directed and unweighted. Every edge has cost 1.
- Return the number of edges in a shortest path from `start` to `goal`.
- Return 0 when `start === goal`, even if the node has no edges.
- Return -1 when no path exists.
- Duplicate edges and self-loops are allowed and do not change the result.
- The graph may have cycles.
- Node names are non-empty strings.

Examples:
- `[{ from: "A", to: "B" }, { from: "B", to: "C" }]`, start `"A"`, goal `"C"` -> `2`
- `[{ from: "A", to: "B" }, { from: "B", to: "C" }, { from: "A", to: "C" }]`, start `"A"`, goal `"C"` -> `1`
- Edges in the other direction do not help: with only `B -> A`, start `"A"`, goal `"B"` -> `-1`

The function is pure.
