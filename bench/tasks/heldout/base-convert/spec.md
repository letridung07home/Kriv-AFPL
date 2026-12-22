# Convert numbers between bases

Implement:

```ts
export function convertBase(text: string, fromBase: number, toBase: number): string;
```

Convert a signed integer written in `fromBase` to its representation in `toBase`.

Rules:
- `fromBase` and `toBase` must be integers from 2 to 36 inclusive. Otherwise throw `new Error("invalid base")`.
- `text` is an optional single leading `-`, then one or more digits. Digits are `0`-`9` for values 0-9 and `a`-`z` or `A`-`Z` for values 10-35 (case-insensitive). Each digit must be less than `fromBase`.
- `text` is not trimmed: spaces, a leading `+`, underscores, and any other character are invalid.
- If `text` has no digits, has a bad character, or has a digit outside `fromBase`, throw `new Error("invalid digits")`.
- Return the value in `toBase` with uppercase digits for values 10-35, no leading zeros (except `"0"`), and a leading `-` when negative. `"-0"` converts to `"0"`.
- The function is pure.

Examples:
- `convertBase("255", 10, 16)` -> `"FF"`
- `convertBase("ff", 16, 10)` -> `"255"`
- `convertBase("1010", 2, 10)` -> `"10"`
- `convertBase("zz", 36, 10)` -> `"1295"`
- `convertBase("-7f", 16, 2)` -> `"-1111111"`
