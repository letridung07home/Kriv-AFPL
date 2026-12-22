# Compare semantic versions

Implement `compareVersions(a: string, b: string): number`:

```ts
export function compareVersions(a: string, b: string): number;
```

Rules:
- A version string is exactly three parts separated by `.`: `MAJOR.MINOR.PATCH`.
- Each part is a non-negative decimal integer: one or more ASCII digits `0`-`9`, with no leading zeros unless the part is exactly `"0"`.
- Anything else (a missing or extra part, an empty part, spaces, signs, non-digit characters, or a leading zero) throws `new Error("invalid version")`.
- Compare the parts numerically, from `MAJOR` to `MINOR` to `PATCH`.
- Return `-1` when `a < b`, `0` when `a == b`, and `1` when `a > b`.
- Parts can be larger than 32-bit integers; compare them as numbers, not as strings.

Examples:
- `compareVersions("1.2.3", "1.2.4")` -> `-1`
- `compareVersions("1.10.0", "1.9.9")` -> `1`
- `compareVersions("2.0.0", "2.0.0")` -> `0`
- `compareVersions("01.2.3", "1.2.3")` throws `Error("invalid version")`

The function is pure.
