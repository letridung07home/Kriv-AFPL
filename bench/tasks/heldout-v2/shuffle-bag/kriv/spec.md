# Seven-bag random piece generator

Implement `fn next_pieces(count: Int) -> [String] needs { random }`.

The seven piece names are `"I"`, `"J"`, `"L"`, `"O"`, `"S"`, `"T"`, and `"Z"`, in that fixed starting order.

Rules:
- Each new bag starts as the list `["I", "J", "L", "O", "S", "T", "Z"]`.
- Shuffle a new bag with this exact Fisher-Yates form:
  1. Start with the fixed list above.
  2. For `i` from `6` down to `1`:
     - Call `j = random.int(i + 1)` (once per step, in this order: `random.int(7)`, `random.int(6)`, `random.int(5)`, `random.int(4)`, `random.int(3)`, `random.int(2)`).
     - Swap the elements at positions `i` and `j`.
- Draw pieces from the front of the current bag, in list order, until `count` pieces are returned. When the current bag is empty and another piece is needed, shuffle a new bag (all 6 calls) even if only one piece is needed from it, then continue.
- For `count == 0`, return `[]` and do not call `random.int`.
- For `count < 0`, fail with `"invalid count"` and do not call `random.int`.
- Return a new list of `count` piece names.
- Use only `random.int`; do not use any other random source.

Example: with `count = 7` and `random.int` returning `0` on all six calls:
- `i = 6`, `j = 0`: `["Z", "J", "L", "O", "S", "T", "I"]`
- `i = 5`, `j = 0`: `["T", "J", "L", "O", "S", "Z", "I"]`
- `i = 4`, `j = 0`: `["S", "J", "L", "O", "T", "Z", "I"]`
- `i = 3`, `j = 0`: `["O", "J", "L", "S", "T", "Z", "I"]`
- `i = 2`, `j = 0`: `["L", "J", "O", "S", "T", "Z", "I"]`
- `i = 1`, `j = 0`: `["J", "L", "O", "S", "T", "Z", "I"]`
So the result is `["J", "L", "O", "S", "T", "Z", "I"]` and the calls were `7, 6, 5, 4, 3, 2`.

Example: with `count = 8` and all six calls returning `0` for each bag, the result is `["J", "L", "O", "S", "T", "Z", "I", "J"]`, with 12 calls: `7, 6, 5, 4, 3, 2` twice.

Example: with `fake.seed(42)` and no script, `next_pieces(14)` returns `["L", "S", "Z", "I", "O", "J", "T", "J", "S", "O", "T", "I", "Z", "L"]`, with calls `7, 6, 5, 4, 3, 2` twice. Each aligned block of seven pieces is a permutation of the seven names; a piece can appear again in the next bag.

## Kriv translation notes

- The TypeScript baseline passes an `Rng` interface with `nextInt(maxExclusive)`. Kriv v0 has no interfaces, first-class functions, or closures, so this task uses the `random` capability instead: `random.int(n)` replaces `rng.nextInt(n)`, and `next_pieces` lists `needs { random }`.
- Tests script the values with `fake.random([...])` before the call and observe the arguments with `fake.random_calls()`. Each script value must satisfy `0 <= value < n`, else `KRV-R004`. `fake.random` does not clear the call log, so a test that scripts two calls sees both sets of calls.
- One test uses `fake.seed(42)` instead of a script. The fake `random.int` uses the SplitMix64 generator defined in the reference: 64-bit unsigned wrapping state, `state += 0x9E3779B97F4A7C15`, then the mixing steps, rejection sampling, and `z mod n`. With seed 42, the first bag is `["L", "S", "Z", "I", "O", "J", "T"]` and the second is `["J", "S", "O", "T", "I", "Z", "L"]`.
- `Int` is always an integer, so a non-integer count has no Kriv form; the invalid-count test uses `-1`.
