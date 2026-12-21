# Evaluate arithmetic expressions

Implement `evalExpr(input: string): EvalResult` with:

```ts
export type EvalResult =
  | { ok: true; value: number }
  | { ok: false; error: string };
```

Evaluate an integer arithmetic expression:
- Tokens: non-negative integer literals (one or more digits; leading zeros allowed), the operators `+ - * /`, and parentheses `(` `)`. Spaces are allowed and ignored.
- Precedence: `*` and `/` bind tighter than `+` and `-`. Operators of the same precedence evaluate left to right. Parentheses group.
- All numbers and results are integers. Division truncates toward zero.
- There are no unary operators: `-5` and `1 * -2` are invalid. A binary operator must be followed by a number or `(`. There is no implicit multiplication: `2(3)` is invalid.
- A syntax error is any token the grammar does not allow, including an empty input or leftover tokens. Check the whole expression for syntax before evaluating. If there is a syntax error, return `{ ok: false, error: "syntax" }`.
- Division by zero is evaluated without short-circuiting (so `0 * (1 / 0)` is an error). If the expression is syntactically valid and any division by zero is evaluated, return `{ ok: false, error: "division by zero" }`.

Examples:
- `"1 + 2 * 3"` -> `{ ok: true, value: 7 }`
- `"(1 + 2) * 3"` -> `{ ok: true, value: 9 }`
- `"7 / 2"` -> `{ ok: true, value: 3 }`
- `"(0 - 7) / 2"` -> `{ ok: true, value: -3 }`
- `"1 / 0"` -> `{ ok: false, error: "division by zero" }`
- `"1 +"` -> `{ ok: false, error: "syntax" }`
- `"2(3)"` -> `{ ok: false, error: "syntax" }`

The function is pure.
