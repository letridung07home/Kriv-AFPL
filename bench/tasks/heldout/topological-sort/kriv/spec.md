# Topological sort

Implement this type and function:

```kriv
type Edge = { from_node: Int, to_node: Int }

fn topo_sort(n: Int, edges: [Edge]) -> [Int] | Null
```

Rules:
- Nodes are numbered `0` to `n - 1`. `n` must be non-negative; otherwise fail with `"invalid n"`.
- Each edge `Edge { from_node, to_node }` means `from_node` must come before `to_node`. Both endpoints must be in `0` to `n - 1`; otherwise fail with `"invalid edge"`.
- Duplicate edges (the same `from_node` and `to_node`) count once.
- If the graph has a cycle, including a self-loop, return `null`.
- Otherwise return a topological order of all `n` nodes. When several orders are possible, return the lexicographically smallest one: at each step pick the smallest node whose incoming edges have all been satisfied.
- The function is pure.

Examples:
- `n = 3`, edges `[0 -> 2, 1 -> 2]` -> `[0, 1, 2]`.
- `n = 2`, edges `[0 -> 1, 1 -> 0]` -> `null`.
- `n = 0`, no edges -> `[]`.

## Kriv translation notes

- `Int` has no non-integer values, so the TypeScript test case `topoSort(1.5, [])` has no Kriv form and is omitted; the negative-`n` case stays.
- Struct fields are snake_case (`from_node`, `to_node`), and the result type is `[Int] | Null`. Tests narrow a non-null result with `if result == null { fail ... }` before comparing it to a list.
