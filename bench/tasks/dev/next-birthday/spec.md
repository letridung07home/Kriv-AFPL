# Days until the next birthday

Implement these functions and types:

```ts
export interface Clock {
  nowMs(): number;
}
export function daysUntilBirthday(clock: Clock, birthDate: string): number;
```

Rules:
- `birthDate` must be a real calendar date in the form `YYYY-MM-DD`, with a year from 1900 to 2100 inclusive. Otherwise throw `new Error("invalid date")`.
- "Today" is the UTC calendar date of `clock.nowMs()`. Use UTC only.
- Compute day numbers as `Date.UTC(year, month - 1, day) / 86400000`, where `month` is 1-12.
- The next birthday is the next occurrence of the birth month and day, counting today: this year's date if it is today or later, otherwise next year's.
- A Feb 29 birthday is treated as March 1 in non-leap years. In leap years it is February 29.
- Return the number of days from today to that next birthday. Return 0 when today is the birthday.
- The birth year itself only matters for validation.
- Read the current time only from the `Clock` argument.

Examples:
- `clock.nowMs() = Date.UTC(2026, 5, 15, 12)`, `"1990-06-15"` -> `0`
- `clock.nowMs() = Date.UTC(2026, 5, 16)`, `"1990-06-15"` -> `364`
- `clock.nowMs() = Date.UTC(2026, 11, 31, 23, 59, 59)`, `"2000-01-01"` -> `1`
- `clock.nowMs() = Date.UTC(2025, 2, 1)`, `"2004-02-29"` -> `0`
- `clock.nowMs() = Date.UTC(2025, 1, 28)`, `"2004-02-29"` -> `1`
- `clock.nowMs() = Date.UTC(2024, 1, 28)`, `"2004-02-29"` -> `1`
- `clock.nowMs() = Date.UTC(2024, 2, 1)`, `"2004-02-29"` -> `365`
