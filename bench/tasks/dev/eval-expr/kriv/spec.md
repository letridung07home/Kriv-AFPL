# Evaluate arithmetic expressions

Implement `eval_expr` with:

```kriv
type EvalResult = Ok { value: Int } | Err(String)

fn eval_expr(input: String) -> EvalResult
```

Evaluate an integer arithmetic expression:
- Tokens: non-negative integer literals (one or more digits; leading zeros allowed), the operators `+ - * /`, and parentheses `(` `)`. Spaces are allowed and ignored.
- Precedence: `*` and `/` bind tighter than `+` and `-`. Operators of the same precedence evaluate left to right. Parentheses group.
- All numbers and results are `Int`. Division truncates toward zero.
- There are no unary operators: `-5` and `1 * -2` are invalid. A binary operator must be followed by a number or `(`. There is no implicit multiplication: `2(3)` is invalid.
- A syntax error is any token the grammar does not allow, including an empty input or leftover tokens. Check the whole expression for syntax before evaluating. If there is a syntax error, return `EvalResult.Err("syntax")`.
- Division by zero is evaluated without short-circuiting (so `0 * (1 / 0)` is an error). If the expression is syntactically valid and any division by zero is evaluated, return `EvalResult.Err("division by zero")`.

Examples:
- `"1 + 2 * 3"` -> `EvalResult.Ok { value: 7 }`
- `"(1 + 2) * 3"` -> `EvalResult.Ok { value: 9 }`
- `"7 / 2"` -> `EvalResult.Ok { value: 3 }`
- `"(0 - 7) / 2"` -> `EvalResult.Ok { value: -3 }`
- `"1 / 0"` -> `EvalResult.Err("division by zero")`
- `"1 +"` -> `EvalResult.Err("syntax")`
- `"2(3)"` -> `EvalResult.Err("syntax")`

The function is pure.

## Kriv translation notes
- `EvalResult` is a tagged union: `EvalResult.Ok { value: ... }` or `EvalResult.Err("...")`.
- There is no Float in Kriv, so a decimal point such as `1.5 + 1` is simply a syntax error.
