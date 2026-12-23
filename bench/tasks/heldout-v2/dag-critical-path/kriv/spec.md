# Find the longest dependency chain

Implement these types and function:

```kriv
type Job = { id: String, duration: Int, deps: [String] }
type CriticalPath = { duration: Int, path: [String] }

fn critical_path(jobs: [Job]) -> CriticalPath
```

Rules:
- `jobs` is a directed acyclic graph of jobs. Each job has a non-empty `id`, a non-negative `duration`, and a list of `deps` (job ids it directly depends on).
- Validate jobs in input order before computing:
  1. For each job in input order: an empty `id` fails with `"invalid id"`; a negative `duration` fails with `"invalid duration"`; a repeated `id` fails with `"duplicate id"`.
  2. For each job in input order, for each entry in `deps` in list order: if the id is not a job id, fail with `"unknown dependency: " + dep`; if the same dep id appears more than once in the same job's `deps`, fail with `"duplicate dependency: " + dep`.
  3. If the graph has a cycle (including a job that depends on itself), fail with `"cycle"`.
- A path starts at a job with no `deps` and follows dependencies: each next job lists the previous job in its `deps`. A path may end at any job.
- A path's duration is the sum of the durations of its jobs.
- Return the path with the largest duration.
- Break duration ties by lexicographic order of the path id sequence, compared element by element with `<`: at the first different id, the smaller id wins. If one sequence is a prefix of the other, the shorter sequence wins.
- `jobs = []` returns `CriticalPath { duration: 0, path: [] }`.
- The function is pure and does not mutate the input.

Examples:
- `a: 3; b: 2, deps [a]; c: 4, deps [a]; d: 5, deps [b, c]` -> `CriticalPath { duration: 12, path: ["a", "c", "d"] }`.
- `a: 2; b: 3, deps [a]; x: 4; y: 1, deps [x]` -> `CriticalPath { duration: 5, path: ["a", "b"] }` (same duration as `["x", "y"]`; `"a" < "x"`).
- `z: 0; a: 0, deps [z]; m: 0; n: 0, deps [m]` -> `CriticalPath { duration: 0, path: ["m"] }` (`["m"]` is a prefix of `["m", "n"]`, so the shorter path wins).

## Kriv translation notes

- `Int` only holds integer values, so Kriv needs no non-integer duration check; the TypeScript tests use only integers in both languages.
- String `<` comparison in Kriv uses scalar order; all test ids are ASCII, so it matches the TypeScript string order.
- The tests compare `CriticalPath` structs with `==`; Kriv compares structs structurally, including the `path` list.
