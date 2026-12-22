# Topological sort

Implement this interface and function:

```ts
export interface Edge {
  fromNode: number;
  toNode: number;
}
export function topoSort(n: number, edges: Edge[]): number[] | null;
```

Rules:
- Nodes are numbered `0` to `n - 1`. `n` must be a non-negative integer; otherwise throw `new Error("invalid n")`.
- Each edge `{ fromNode, toNode }` means `fromNode` must come before `toNode`. Both endpoints must be integers from `0` to `n - 1`; otherwise throw `new Error("invalid edge")`.
- Duplicate edges (the same `fromNode` and `toNode`) count once.
- If the graph has a cycle, including a self-loop, return `null`.
- Otherwise return a topological order of all `n` nodes. When several orders are possible, return the lexicographically smallest one: at each step pick the smallest node whose incoming edges have all been satisfied.
- The function is pure.

Examples:
- `n = 3`, edges `[0 -> 2, 1 -> 2]` -> `[0, 1, 2]`.
- `n = 2`, edges `[0 -> 1, 1 -> 0]` -> `null`.
- `n = 0`, no edges -> `[]`.
