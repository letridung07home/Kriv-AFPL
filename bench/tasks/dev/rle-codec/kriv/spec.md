# Run-length codec

Implement two functions (pure):

- `fn rle_encode(text: String) -> String`: groups equal consecutive characters. Each run becomes the character followed by its count in base 10. Counts are always written, even for a run of 1. `""` encodes to `""`.
- `fn rle_decode(encoded: String) -> String`: the inverse. `""` decodes to `""`.

Input rules:
- Characters allowed in runs are ASCII letters (`A-Z`, `a-z`) and the space character.
- In encoded text each run is one allowed character followed by a positive integer count. The count has no leading zero (the first digit is `1-9`), may have more digits after it, and is followed by the next run or the end of the string.
- `rle_encode` fails with `"invalid input"` if `text` has any character other than ASCII letters and spaces.
- `rle_decode` fails with `"invalid input"` if the text is not a valid sequence of runs (missing count, count zero, leading zero in count, a character that is not allowed, or trailing characters).

Examples:
- `rle_encode("aaabbc")` -> `"a3b2c1"`
- `rle_encode("a")` -> `"a1"`
- `rle_encode("a  b")` -> `"a1 2b1"`
- `rle_decode("a3b2c1")` -> `"aaabbc"`
- `rle_decode("a0")` fails with `"invalid input"`

## Kriv translation notes

- The TypeScript `throw new Error("invalid input")` becomes `fail "invalid input"`; tests use `expect_fail`.
