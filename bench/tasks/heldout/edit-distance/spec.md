# Levenshtein edit distance

Implement `editDistance(a: string, b: string): number`.

Rules:
- Return the minimum number of single-character edits needed to change `a` into `b`.
- Allowed edits are inserting one character, deleting one character, and substituting one character for another; each costs 1.
- Compare strings character by character. Empty strings are allowed: the distance from an empty string to a string of length `n` is `n`.
- The function is pure.

Examples:
- `editDistance("kitten", "sitting")` -> `3`
- `editDistance("flaw", "lawn")` -> `2`
- `editDistance("saturday", "sunday")` -> `3`
- `editDistance("", "abc")` -> `3`
