# Render a template

Implement `renderTemplate(template: string, values: Record<string, string>): string`:

```ts
export function renderTemplate(template: string, values: Record<string, string>): string;
```

Rules:
- Scan `template` from left to right.
- `{{` opens a placeholder. The placeholder closes at the next `}}` after the opening braces.
- The text between `{{` and `}}` must be a valid name: one or more ASCII characters, where the first character is a letter `A`-`Z`/`a`-`z` or `_`, and each later character is a letter, a digit `0`-`9`, or `_`. Spaces are not allowed inside the braces.
- If a placeholder has no closing `}}`, or has an invalid name, throw `new Error("invalid template")`.
- Replace each placeholder with the matching value from `values`. If the name is not a key of `values`, throw `new Error("missing value: " + name)`.
- Substitution happens in one pass: text inserted for a placeholder is not scanned again.
- A single `{`, a single `}`, and `}}` outside a placeholder are copied literally.

Examples:
- `renderTemplate("Hello, {{name}}!", { name: "Ada" })` -> `"Hello, Ada!"`
- `renderTemplate("{{a}}-{{b}}", { a: "x", b: "y" })` -> `"x-y"`
- `renderTemplate("{{x}}", { x: "{{y}}", y: "no" })` -> `"{{y}}"`
- `renderTemplate("See {x} } here", {})` -> `"See {x} } here"`
- `renderTemplate("{{name}}", {})` throws `Error("missing value: name")`

The function is pure.
