# Evaluate Roman numeral arithmetic

Implement `fn evaluate_roman(expression: String) -> String`.

The expression is a single arithmetic operation between two Roman numerals:
`<numeral> <op> <numeral>`, where `<op>` is one of `+`, `-`, `*`, `/`.

## Tokens and errors

- Spaces and tabs are allowed anywhere between tokens and are ignored. No other whitespace is allowed; a newline or other character becomes part of a numeral token.
- Split the input into tokens as follows: skip spaces and tabs; a single character from `+ - * /` is an operator token; otherwise collect a maximal run of characters that are not spaces, tabs, or operator characters as a numeral token.
- The expression must have exactly three tokens: a numeral token, an operator token, then a numeral token. A numeral token cannot be an operator character. Otherwise fail with `"invalid expression"`.
- Then validate the left numeral, then the right numeral (see below). Otherwise fail with `"invalid numeral"`.
- For `/`: if the right numeral is zero, fail with `"division by zero"`.
- Compute the result with integer arithmetic. Division truncates toward zero. If the result is less than 1 or greater than 3999, fail with `"out of range"`.
- Return the canonical uppercase Roman numeral for the result (always 1 to 3999).

Check order: token shape first (`invalid expression`), then numerals left to right (`invalid numeral`), then division by zero (`division by zero`), then range (`out of range`).

## Roman numerals

A valid numeral token is either `N`, which has value 0, or one of the canonical Roman numerals for 1 to 3999. Only the standard subtractive forms are valid. A numeral is canonical when it equals the concatenation of the entries below for its value:

- Thousands: `""`, `M`, `MM`, `MMM` for 0 to 3.
- Hundreds: `""`, `C`, `CC`, `CCC`, `CD`, `D`, `DC`, `DCC`, `DCCC`, `CM` for 0 to 9.
- Tens: `""`, `X`, `XX`, `XXX`, `XL`, `L`, `LX`, `LXX`, `LXXX`, `XC` for 0 to 9.
- Ones: `""`, `I`, `II`, `III`, `IV`, `V`, `VI`, `VII`, `VIII`, `IX` for 0 to 9.

So valid numerals include `I`, `IV`, `IX`, `XL`, `XC`, `CD`, `CM`, `MCMXCIV`, `MMMCMXCIX`. Invalid numerals include empty text, lowercase letters, other characters, and non-canonical forms such as `IIII`, `VX`, `IC`, `XXXX`, `LL`, `VV`, `DD`, `MCMC`, and numbers above 3999 such as `MMMM`. `N` is valid only as an input; the result is never 0 and is never returned as `N`.

## Examples

- `evaluate_roman("I + I")` -> `"II"`
- `evaluate_roman("IV + VI")` -> `"X"`
- `evaluate_roman("X - I")` -> `"IX"`
- `evaluate_roman("XL * L")` -> `"MM"`
- `evaluate_roman("X / III")` -> `"III"`
- `evaluate_roman("V / N")` fails with `"division by zero"`
- `evaluate_roman("MMMCMXCIX + I")` fails with `"out of range"`
- `evaluate_roman("IIII + I")` fails with `"invalid numeral"`
- `evaluate_roman("I +")` fails with `"invalid expression"`

The function is pure.

## Kriv translation notes

- The TypeScript and Kriv tasks use the same signature shape and the same test names and test counts. Kriv `Int` division truncates toward zero, which matches the TypeScript `Math.trunc` rule for positive operands.
- Kriv has no regular expressions; tokenizing and numeral validation are written with character loops and helper functions.
- `String.len` and scalar indexing (`s[i]`) are used for token and line parsing; strings are compared by scalar order, which matches the ASCII ordering of section and key names.
