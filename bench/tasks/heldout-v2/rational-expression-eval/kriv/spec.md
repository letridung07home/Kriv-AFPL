# Evaluate rational arithmetic expressions

Implement `fn evaluate_rational(expression: String) -> String`.

Evaluate an arithmetic expression exactly over rational numbers.

Tokens and grammar:
- Tokens: non-negative integer literals (one or more ASCII digits `0`-`9`; leading zeros are allowed), the binary operators `+`, `-`, `*`, `/`, parentheses `(` and `)`, and unary `-`.
- Only ASCII space and tab are whitespace. They are allowed between tokens, and before or after the whole input. Any other character, including a newline, is invalid.
- Grammar, from low to high precedence:
  - `expr := term (("+" | "-") term)*`
  - `term := unary (("*" | "/") unary)*`
  - `unary := "-" unary | primary`
  - `primary := number | "(" expr ")"`
- Binary operators of the same precedence are left-associative. Unary `-` may repeat (`--4` is `4`) and binds tighter than `*` and `/`, so `-2 * 3` is `(-2) * 3` and `2 * -3` is `2 * (-3)`. There is no unary `+`, and there is no implicit multiplication (`2(3)` is invalid).

Parsing and evaluation:
- Parse and validate the whole expression first. Any syntax error, including an empty or whitespace-only expression or leftover input, fails with `"invalid expression"`.
- A syntax error always wins over division by zero: for example `1/0 + (` fails with `"invalid expression"`.
- After the whole expression parses, evaluate it exactly. All subexpressions are evaluated; nothing is skipped. A division whose right operand is zero (including `0/0`) fails with `"division by zero"`, so `0 * (1 / 0)` fails with `"division by zero"`.
- Every value is an exact rational number. Reduce every result to lowest terms with a positive denominator: let `g = gcd(|numerator|, |denominator|)`, divide both by `g`, and move a negative sign to the numerator. Zero is always `0/1`.
- Format the result with `str.from_int` as `numerator` when the denominator is 1, otherwise `numerator + "/" + denominator`. The denominator is always positive and has no leading zeros, and a negative sign appears only on the numerator. For example `"1/2"`, `"-1/2"`, `"5/6"`, `"2"`, `"0"`.

Examples:
- `"1/2 + 1/3"` -> `"5/6"`
- `"2/4"` -> `"1/2"`
- `"-2/4"` -> `"-1/2"`
- `"1 - 1/2"` -> `"1/2"`
- `"(1/2) / (3/4)"` -> `"2/3"`
- `"10 - 3 - 2"` -> `"5"`
- `"8 / 4 / 2"` -> `"1"`
- `"-2 * 3"` -> `"-6"`
- `"--4"` -> `"4"`
- `"2 - -3"` -> `"5"`
- `"0/5"` -> `"0"`
- `"1/0"` -> fails with `"division by zero"`
- `"1 +"` -> fails with `"invalid expression"`
- `"+1"` -> fails with `"invalid expression"`

The function is pure. Test inputs stay small enough that 64-bit integer intermediates do not overflow.

## Kriv translation notes

- The function is pure and lists no `needs`.
- Error messages use `fail "invalid expression"` and `fail "division by zero"`. Kriv `Int` is 64-bit signed with wrapping arithmetic; test inputs stay small so intermediates do not overflow.
- There is no Float in Kriv, so a decimal point such as `1.5 + 1` is simply an invalid character and fails with `"invalid expression"`.
- A literal too large for `str.parse_int` returns `null`; treat that as `"invalid expression"`.
