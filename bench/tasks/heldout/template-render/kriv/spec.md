# Render a template

Implement `render_template`:

```kriv
fn render_template(template: String, values: Map<String>) -> String
```

Rules:
- Scan `template` from left to right.
- `{{` opens a placeholder. The placeholder closes at the next `}}` after the opening braces.
- The text between `{{` and `}}` must be a valid name: one or more ASCII characters, where the first character is a letter `A`-`Z`/`a`-`z` or `_`, and each later character is a letter, a digit `0`-`9`, or `_`. Spaces are not allowed inside the braces.
- If a placeholder has no closing `}}`, or has an invalid name, fail with `"invalid template"`.
- Replace each placeholder with the matching value from `values`. If the name is not a key of `values`, fail with `"missing value: " + name`.
- Substitution happens in one pass: text inserted for a placeholder is not scanned again.
- A single `{`, a single `}`, and `}}` outside a placeholder are copied literally.

Examples:
- `render_template("Hello, {{name}}!", { "name": "Ada" })` -> `"Hello, Ada!"`
- `render_template("{{a}}-{{b}}", { "a": "x", "b": "y" })` -> `"x-y"`
- `render_template("{{x}}", { "x": "{{y}}", "y": "no" })` -> `"{{y}}"`
- `render_template("See {x} } here", {})` -> `"See {x} } here"`
- `render_template("{{name}}", {})` fails with `"missing value: name"`

The function is pure.

## Kriv translation notes

- The TypeScript version takes `Record<string, string>`; the Kriv version takes `Map<String>`. A missing key is checked with `values.has(name)` or a `null` result from `values.get(name)`.
- Kriv `Map` and test literals use string keys: `{ "name": "Ada" }`.
