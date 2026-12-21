# Run-length codec

Implement two functions:

- `rleEncode(text: string): string` groups equal consecutive characters. Each run becomes the character followed by its count in base 10. Counts are always written, even for a run of 1. `""` encodes to `""`.
- `rleDecode(encoded: string): string` is the inverse. `""` decodes to `""`.

Input rules:
- Characters allowed in runs are ASCII letters (`A-Z`, `a-z`) and the space character.
- In encoded text each run is one allowed character followed by a positive integer count. The count has no leading zero (the first digit is `1-9`), may have more digits after it, and is followed by the next run or the end of the string.
- Throw `new Error("invalid input")` from `rleEncode` if `text` has any character other than ASCII letters and spaces.
- Throw `new Error("invalid input")` from `rleDecode` if the text is not a valid sequence of runs (missing count, count zero, leading zero in count, a character that is not allowed, or trailing characters).

Examples:
- `rleEncode("aaabbc")` -> `"a3b2c1"`
- `rleEncode("a")` -> `"a1"`
- `rleEncode("a  b")` -> `"a1 2b1"`
- `rleDecode("a3b2c1")` -> `"aaabbc"`
- `rleDecode("a0")` throws `Error("invalid input")`

Both functions are pure.
