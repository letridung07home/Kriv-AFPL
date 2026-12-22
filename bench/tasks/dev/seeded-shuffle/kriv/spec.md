# Seeded shuffle

Implement `fn seeded_shuffle(items: [Int]) -> [Int] needs { random }`.

`random.int(n)` returns an integer in `[0, n)`. Return a new list that shuffles `items` with this exact Fisher-Yates form:
1. Copy `items` into a new list `out`.
2. For `i` from `out.len - 1` down to `1`:
   - Call `j = random.int(i + 1)` (once per step, in this order).
   - Swap `out[i]` and `out[j]`.
3. Return `out`.

For an empty list or a one-element list, do not call `random.int`. Do not change `items`.

Example: `items = [1, 2, 3]`, and `random.int` returns `0` on the first call and `0` on the second call:
- `i = 2`, `j = 0`: `[3, 2, 1]`
- `i = 1`, `j = 0`: `[2, 3, 1]`
So the result is `[2, 3, 1]` and the calls were `random.int(3)`, `random.int(2)`.

## Kriv translation notes

- The TypeScript baseline passes an `Rng` interface. Kriv v0 has no interfaces, first-class functions or closures, so this task uses the `random` capability instead: `random.int(n)` replaces `rng.nextInt(n)`, and the function lists `needs { random }`.
- Tests script the random values with `fake.random([...])` before the call and observe the arguments with `fake.random_calls()`. Each call takes the next script value, which must satisfy `0 <= value < n` (else KRV-R004). In the small-list test the script is empty (`fake.random([])`), so any call would fail with KRV-R004.
- Kriv has no reference-identity operator, and `==` on lists is structural: the two identity checks become mutation checks. After checking that `items` keeps its original values, mutate the returned list (`result[0] = 99`, or `out.push(8)` for the one-element case) and check that `items` still has its original values. Returning a copy passes; returning the input handle fails.
