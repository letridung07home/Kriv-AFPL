# Shortest path length

Implement `shortest_path(edges: [Edge], start: String, goal: String) -> Int` with:

```kriv
type Edge = { source: String, target: String }

fn shortest_path(edges: [Edge], start: String, goal: String) -> Int
```

The graph is directed and unweighted. Every edge has cost 1.
- Return the number of edges in a shortest path from `start` to `goal`.
- Return 0 when `start == goal`, even if the node has no edges.
- Return -1 when no path exists.
- Duplicate edges and self-loops are allowed and do not change the result.
- The graph may have cycles.
- Node names are non-empty strings.

Examples:
- `[Edge { source: "A", target: "B" }, Edge { source: "B", target: "C" }]`, start `"A"`, goal `"C"` -> `2`
- `[Edge { source: "A", target: "B" }, Edge { source: "B", target: "C" }, Edge { source: "A", target: "C" }]`, start `"A"`, goal `"C"` -> `1`
- Edges in the other direction do not help: with only `B -> A`, start `"A"`, goal `"B"` -> `-1`

The function is pure.

## Kriv translation notes

- `from` is a reserved Kriv keyword and cannot be a field name, so the edge fields are named `source` and `target`. They hold the TypeScript `from` and `to` values.
- The function name is `shortest_path`; the function is pure.
