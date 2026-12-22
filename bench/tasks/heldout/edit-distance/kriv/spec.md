# Levenshtein edit distance

Implement `fn edit_distance(a: String, b: String) -> Int`.

Rules:
- Return the minimum number of single-character edits needed to change `a` into `b`.
- Allowed edits are inserting one character, deleting one character, and substituting one character for another; each costs 1.
- Compare strings character by character (`s[i]` is a one-character `String`). Empty strings are allowed: the distance from an empty string to a string of length `n` is `n`.
- The function is pure.

Examples:
- `edit_distance("kitten", "sitting")` -> `3`
- `edit_distance("flaw", "lawn")` -> `2`
- `edit_distance("saturday", "sunday")` -> `3`
- `edit_distance("", "abc")` -> `3`

## Kriv translation notes

- The TypeScript tests compare `a[i - 1] === b[j - 1]` as characters; the Kriv tests use the same strings, and `s[i]` yields a one-character `String`, which compares with `==`.
