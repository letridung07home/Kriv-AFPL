# Generate a random password

Implement these functions and types:

```ts
export interface Rng {
  nextInt(maxExclusive: number): number;
}
export function generatePassword(length: number, rng: Rng): string;
```

Rules:
- `length` must be an integer from 1 to 64 inclusive. Otherwise throw `new Error("invalid length")` before calling `rng`.
- The character classes, in this order:
  0. lowercase: `abcdefghijklmnopqrstuvwxyz` (26 characters)
  1. uppercase: `ABCDEFGHIJKLMNOPQRSTUVWXYZ` (26 characters)
  2. digits: `0123456789` (10 characters)
  3. symbols: `!@#$%^&*-_=+` (12 characters)
- For each of the `length` characters, in order:
  - Call `c = rng.nextInt(4)` to choose the class 0 to 3.
  - Call `i = rng.nextInt(size)` where `size` is the number of characters in that class.
  - Append the character at index `i` of that class.
- That is exactly two `rng.nextInt` calls per character: the class call, then the index call.
- Return the password as a string.

Example: `length = 4`, and `rng.nextInt` returns `0, 0, 1, 25, 2, 9, 3, 11` in call order:
- class 0, index 0 -> `a`
- class 1, index 25 -> `Z`
- class 2, index 9 -> `9`
- class 3, index 11 -> `+`

So the result is `"aZ9+"`, and the arguments to `nextInt` were `4, 26, 4, 26, 4, 10, 4, 12`.
