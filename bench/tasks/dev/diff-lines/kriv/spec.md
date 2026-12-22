# Line diff with LCS

Implement `diff_lines` with:

```kriv
type DiffOp = Equal { line: String } | Delete { line: String } | Insert { line: String }

fn diff_lines(a: [String], b: [String]) -> [DiffOp]
```

Return a shortest edit script from `a` to `b`, built with this exact deterministic LCS procedure:
1. Let `n = a.len` and `m = b.len`. Build `lcs[i][j]` = the length of the longest common subsequence of `a[i..n-1]` and `b[j..m-1]`, with `lcs[n][*] = lcs[*][m] = 0`. Fill it from the bottom right:
   - if `a[i] == b[j]`: `lcs[i][j] = 1 + lcs[i + 1][j + 1]`;
   - otherwise `lcs[i][j] = max(lcs[i + 1][j], lcs[i][j + 1])`.
2. Start `i = 0`, `j = 0`, `ops = []`.
3. While `i < n` or `j < m`:
   - If `i < n` and `j < m` and `a[i] == b[j]`: append `DiffOp.Equal { line: a[i] }`, `i += 1`, `j += 1`.
   - Else if `j >= m`, or (`i < n` and `lcs[i + 1][j] >= lcs[i][j + 1]`): append `DiffOp.Delete { line: a[i] }`, `i += 1`.
   - Else: append `DiffOp.Insert { line: b[j] }`, `j += 1`.
4. Return `ops`. Do not change the input lists.

Examples:
- `["a", "b", "c"]` to `["a", "c"]` -> `Equal { line: "a" }`, `Delete { line: "b" }`, `Equal { line: "c" }`
- `["x"]` to `["y"]` -> `Delete { line: "x" }`, `Insert { line: "y" }`
- `["a", "b"]` to `["b", "a"]` -> `Delete { line: "a" }`, `Equal { line: "b" }`, `Insert { line: "a" }`
- `["old", "keep"]` to `["new", "keep"]` -> `Delete { line: "old" }`, `Insert { line: "new" }`, `Equal { line: "keep" }`

The function is pure.

## Kriv translation notes
- `DiffOp` is a tagged union: `DiffOp.Equal { line: ... }`, `DiffOp.Delete { line: ... }`, `DiffOp.Insert { line: ... }`. The TypeScript struct with a string `kind` field is gone.
