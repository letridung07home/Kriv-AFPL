# Generate a random password

Implement this function:

```kriv
fn generate_password(length: Int) -> String needs { random }
```

Rules:
- `length` must be from 1 to 64 inclusive. Otherwise fail with `"invalid length"` before calling `random.int`.
- The character classes, in this order:
  0. lowercase: `abcdefghijklmnopqrstuvwxyz` (26 characters)
  1. uppercase: `ABCDEFGHIJKLMNOPQRSTUVWXYZ` (26 characters)
  2. digits: `0123456789` (10 characters)
  3. symbols: `!@#$%^&*-_=+` (12 characters)
- For each of the `length` characters, in order:
  - Call `random.int(4)` to choose the class 0 to 3.
  - Call `random.int(size)` where `size` is the number of characters in that class.
  - Append the character at index `i` of that class.
- That is exactly two `random.int` calls per character: the class call, then the index call.
- Return the password as a string.

Example: `length = 4`, and `random.int` returns `0, 0, 1, 25, 2, 9, 3, 11` in call order:
- class 0, index 0 -> `a`
- class 1, index 25 -> `Z`
- class 2, index 9 -> `9`
- class 3, index 11 -> `+`

So the result is `"aZ9+"`, and the arguments to `random.int` were `4, 26, 4, 26, 4, 10, 4, 12`.

## Kriv translation notes

- The TypeScript baseline passes an `Rng` interface. Kriv v0 has no interfaces, first-class functions or closures, so this task uses the `random` capability: `random.int(n)` replaces `rng.nextInt(n)`, and `generate_password` lists `needs { random }`.
- Tests script the values with `fake.random([...])` before the call and observe the arguments with `fake.random_calls()`.
- `Int` is always an integer, so the TypeScript case `length = 1.5` cannot be written in Kriv. The invalid-length test keeps `0`, `65`, and `-1`, and checks that no random call was made.
