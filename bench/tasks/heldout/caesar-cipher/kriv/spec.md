# Caesar cipher shift

Implement `fn shift_text(text: String, shift: Int) -> String`.

Shift every ASCII letter in `text` by `shift` positions:

- Uppercase letters `A`-`Z` stay uppercase and wrap inside `A`-`Z`. Lowercase letters `a`-`z` stay lowercase and wrap inside `a`-`z`.
- `shift` is an integer and may be negative, zero, or larger than 26. Normalize it modulo 26.
- Every other character (digits, spaces, punctuation, non-ASCII characters) is copied unchanged.
- Do not fail for any integer shift.
- The function is pure.

Examples:
- `shift_text("Attack at Dawn", 3)` -> `"Dwwdfn dw Gdzq"`
- `shift_text("abc", -1)` -> `"zab"`
- `shift_text("xyz", 3)` -> `"abc"`
- `shift_text("Hi, 42!", 0)` -> `"Hi, 42!"`

## Kriv translation notes

- `Int` has no non-integer values, so `shift` is always an integer. The normalized shift is in `0..25`; a negative shift uses a non-negative remainder.
- `s[i]` returns a one-character `String`, so each letter is found and replaced through the ASCII strings `"abcdefghijklmnopqrstuvwxyz"` and `"ABCDEFGHIJKLMNOPQRSTUVWXYZ"`.
