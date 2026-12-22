# Compare semantic versions

Implement `compare_versions`:

```kriv
fn compare_versions(a: String, b: String) -> Int
```

Rules:
- A version string is exactly three parts separated by `.`: `MAJOR.MINOR.PATCH`.
- Each part is a non-negative decimal integer: one or more ASCII digits `0`-`9`, with no leading zeros unless the part is exactly `"0"`.
- Anything else (a missing or extra part, an empty part, spaces, signs, non-digit characters, or a leading zero) fails with `"invalid version"`.
- Compare the parts numerically, from `MAJOR` to `MINOR` to `PATCH`.
- Return `-1` when `a < b`, `0` when `a == b`, and `1` when `a > b`.
- Parts can be larger than 32-bit integers; compare them as `Int` values, not as strings.

Examples:
- `compare_versions("1.2.3", "1.2.4")` -> `-1`
- `compare_versions("1.10.0", "1.9.9")` -> `1`
- `compare_versions("2.0.0", "2.0.0")` -> `0`
- `compare_versions("01.2.3", "1.2.3")` fails with `"invalid version"`

The function is pure.

## Kriv translation notes

- `Int` is a 64-bit signed integer. A part that does not fit in `Int` (for example `str.parse_int` returns `null`) also fails with `"invalid version"`.
