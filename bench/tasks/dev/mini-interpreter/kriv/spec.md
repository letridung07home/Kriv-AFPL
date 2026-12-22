# Run a tiny program

Implement `run_program(source: String) -> RunResult` with:

```kriv
type RunResult = Ok { output: [String], vars: Map<Int> }
  | Err { error: String, line: Int, output: [String], vars: Map<Int> }

fn run_program(source: String) -> RunResult
```

`source` is a program made of lines, numbered from 1 (lines are separated by `\n`). For each line:
1. Remove a comment: delete everything from the first `#` to the end of the line.
2. Trim whitespace. Skip empty lines.
3. Run the statement:
   - `let <name> = <expr>`: declare a variable. The keyword `let` must be followed by at least one space. Extra spaces after `let` and around `=` are allowed. If `<name>` already exists, fail with `"duplicate variable"`.
   - `<name> = <expr>`: assign to an existing variable. If `<name>` does not exist, fail with `"unknown variable"`.
   - `print <expr>`: evaluate the expression and append its value in base 10 to `output`. The keyword `print` must be followed by at least one space.
   - Any line that does not match one of these forms fails with `"syntax"`.

Names:
- A name matches `[A-Za-z_][A-Za-z0-9_]*` and is case-sensitive.
- `let` and `print` are keywords, not names. Using either as a variable name or inside an expression is a syntax error.

Expressions:
- Tokens: non-negative integer literals (digits), names, parentheses `( )`, unary `-`, and binary `+ - * /`. Whitespace between tokens is ignored.
- `*` and `/` bind tighter than `+` and `-`. Same-precedence operators group left to right. `-` may be unary and binds to the following unary or primary expression.
- Division truncates toward zero. Division by zero fails with `"division by zero"`.
- Any other character or malformed expression fails with `"syntax"`. Trailing tokens after a complete expression also fail with `"syntax"`.
- Reading an undefined name fails with `"unknown variable"`.

Execution and results:
- Stop at the first failing line and return `RunResult.Err { error: error, line: line, output: output, vars: vars }`. `line` is the physical line number (comments and blank lines count). `output` and `vars` hold the state from before the failing statement. A failing `let` does not define its variable; a failing assignment does not change its variable.
- If all lines run, return `RunResult.Ok { output: output, vars: vars }`.

Examples:
```
let a = 2
let b = a * 3 + 1
print b
a = (0 - 7) / 2
print a
```
returns `Ok { output: ["7", "-3"], vars: { a: -3, b: 7 } }`.

```
let x = 5
print x / 0
```
returns `Err { error: "division by zero", line: 2, output: [], vars: { x: 5 } }`.

The function is pure.

## Kriv translation notes

- `Record<string, number>` is `Map<Int>`; results are the tagged variants `RunResult.Ok` and `RunResult.Err`.
- Whitespace means space, tab, carriage return and newline. A line is split at `\n`; surrounding whitespace (including a trailing `\r`) is trimmed.
- Test cases for `1.5` remain syntax errors because `.` is not an expression token.
