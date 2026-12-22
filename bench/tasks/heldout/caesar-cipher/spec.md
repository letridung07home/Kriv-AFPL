# Caesar cipher shift

Implement:

```ts
export function shiftText(text: string, shift: number): string;
```

Shift every ASCII letter in `text` by `shift` positions:

- Uppercase letters `A`-`Z` stay uppercase and wrap inside `A`-`Z`. Lowercase letters `a`-`z` stay lowercase and wrap inside `a`-`z`.
- `shift` is an integer and may be negative, zero, or larger than 26. Normalize it modulo 26.
- Every other character (digits, spaces, punctuation, non-ASCII characters) is copied unchanged.
- Do not throw for any integer shift.
- The function is pure.

Examples:
- `shiftText("Attack at Dawn", 3)` -> `"Dwwdfn dw Gdzq"`
- `shiftText("abc", -1)` -> `"zab"`
- `shiftText("xyz", 3)` -> `"abc"`
- `shiftText("Hi, 42!", 0)` -> `"Hi, 42!"`
