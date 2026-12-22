# Convert numbers between bases

Implement `fn convert_base(text: String, from_base: Int, to_base: Int) -> String`.

Convert a signed integer written in `from_base` to its representation in `to_base`.

Rules:
- `from_base` and `to_base` must be integers from 2 to 36 inclusive. Otherwise fail with `"invalid base"`.
- `text` is an optional single leading `-`, then one or more digits. Digits are `0`-`9` for values 0-9 and `a`-`z` or `A`-`Z` for values 10-35 (case-insensitive). Each digit must be less than `from_base`.
- `text` is not trimmed: spaces, a leading `+`, underscores, and any other character are invalid.
- If `text` has no digits, has a bad character, or has a digit outside `from_base`, fail with `"invalid digits"`.
- Return the value in `to_base` with uppercase digits for values 10-35, no leading zeros (except `"0"`), and a leading `-` when negative. `"-0"` converts to `"0"`.
- The function is pure.

Examples:
- `convert_base("255", 10, 16)` -> `"FF"`
- `convert_base("ff", 16, 10)` -> `"255"`
- `convert_base("1010", 2, 10)` -> `"10"`
- `convert_base("zz", 36, 10)` -> `"1295"`
- `convert_base("-7f", 16, 2)` -> `"-1111111"`

## Kriv translation notes

- `Int` has no non-integer values, so the TypeScript check for base `2.5` is omitted; the range checks use the same `"invalid base"` failure.
- Values use Kriv `Int` (signed 64-bit); the tests stay within that range.
- `s[i]` returns a one-character `String`, so digits are converted through the uppercase digit string `"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"`.
