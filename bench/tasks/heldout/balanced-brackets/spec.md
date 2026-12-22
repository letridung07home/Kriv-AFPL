# Check balanced brackets

Implement:

```ts
export function isBalanced(text: string): boolean;
```

Rules:
- Only brackets and whitespace are allowed. The brackets are `(` `)` `[` `]` `{` `}`. Whitespace is space, tab, line feed, and carriage return.
- Ignore whitespace. Every opening bracket must be closed by the matching closing bracket, and brackets must close in the correct nested order.
- Any other character (letters, digits, punctuation, other whitespace) makes the input invalid: return `false`.
- An empty string or a whitespace-only string is balanced.
- The function is pure.

Examples:
- `"()[]{}"` -> `true`
- `"([{}])"` -> `true`
- `"(]"` -> `false`
- `"(a)"` -> `false`
- `"(()"` -> `false`
