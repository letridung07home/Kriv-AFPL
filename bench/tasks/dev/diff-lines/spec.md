# Line diff with LCS

Implement `diffLines(a: string[], b: string[]): DiffOp[]` with:

```ts
export interface DiffOp {
  kind: "equal" | "delete" | "insert";
  line: string;
}
export function diffLines(a: string[], b: string[]): DiffOp[];
```

Return a shortest edit script from `a` to `b`, built with this exact deterministic LCS procedure:
1. Let `n = a.length` and `m = b.length`. Build `lcs[i][j]` = the length of the longest common subsequence of `a[i..n-1]` and `b[j..m-1]`, with `lcs[n][*] = lcs[*][m] = 0`. Fill it from the bottom right:
   - if `a[i] === b[j]`: `lcs[i][j] = 1 + lcs[i+1][j+1]`;
   - otherwise `lcs[i][j] = max(lcs[i+1][j], lcs[i][j+1])`.
2. Start `i = 0`, `j = 0`, `ops = []`.
3. While `i < n` or `j < m`:
   - If `i < n` and `j < m` and `a[i] === b[j]`: append `{ kind: "equal", line: a[i] }`, `i += 1`, `j += 1`.
   - Else if `j >= m`, or (`i < n` and `lcs[i+1][j] >= lcs[i][j+1]`): append `{ kind: "delete", line: a[i] }`, `i += 1`.
   - Else: append `{ kind: "insert", line: b[j] }`, `j += 1`.
4. Return `ops`. Do not change the input arrays.

Examples:
- `["a", "b", "c"]` to `["a", "c"]` -> equal `a`, delete `b`, equal `c`
- `["x"]` to `["y"]` -> delete `x`, insert `y`
- `["a", "b"]` to `["b", "a"]` -> delete `a`, equal `b`, insert `a`
- `["old", "keep"]` to `["new", "keep"]` -> delete `old`, insert `new`, equal `keep`

The function is pure.
