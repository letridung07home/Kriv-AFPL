# Validate a card number with Luhn

Implement `luhnCheck(number: string): boolean`:

```ts
export function luhnCheck(number: string): boolean;
```

Rules:
- Ignore spaces (`" "`) and hyphens (`"-"`). Any other character that is not an ASCII digit `0`-`9` makes the number invalid.
- After removing spaces and hyphens, there must be at least 2 digits. Otherwise the number is invalid.
- Compute the Luhn sum: starting from the rightmost digit, double every second digit (the rightmost digit is not doubled, the next one is, and so on). If a doubled digit is above 9, subtract 9 from it. Sum all digits.
- Return `true` when the sum is divisible by 10, otherwise `false`.
- Never throw. Invalid input returns `false`. An empty string is invalid.

Examples:
- `"4539 1488 0343 6467"` -> `true`
- `"79927398713"` -> `true`
- `"79927398710"` -> `false`
- `"1234-abc-5678"` -> `false`

The function is pure.
