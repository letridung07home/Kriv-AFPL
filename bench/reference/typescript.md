# TypeScript reference (baseline)

Runtime: Node.js 24 runs `.ts` files directly by removing the type annotations. Use erasable TypeScript only: no `enum`, `namespace`, or constructor parameter properties.

Module rules:
- Each task has one solution file: `src/solution.ts`. Relative imports keep the `.ts` extension, for example `import { helper } from "./helper.ts"`.
- Import types with `import type { Clock } from "./solution.ts"`. Value imports use `import { fn } from "./solution.ts"`.
- Export exactly the functions and types listed in `SPEC.md`. Do not add other exports.

Strict compiler settings: `strict`, `verbatimModuleSyntax`, `erasableSyntaxOnly`, `module: NodeNext`.
- No implicit `any`. Give every parameter and return value a type.
- Narrow `T | null` and `T | undefined` before use.
- Use `Record<string, T>` for string-keyed maps unless the spec says otherwise. Sort keys with `Object.keys(obj).sort()` when order matters.
- `JSON.parse` returns `any`. Check the shape before you use it.

Determinism:
- Side effects arrive as interfaces: `Clock`, `Rng`, `Http`, `FileSystem`. Use only the methods in the interface.
- Never call `Date.now`, `Math.random`, timers, `fetch`, or `node:fs` in a solution. Tests pass fake implementations.
- Throw `Error` only where `SPEC.md` requires it. The message text matters only when the spec gives one.

Tests: read `tests/solution.test.ts` for the exact expectations. Do not edit tests. Run `./check.sh` to compile and test.
