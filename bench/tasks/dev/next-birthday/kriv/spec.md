# Days until the next birthday

Implement `fn days_until_birthday(birth_date: String) -> Int needs { time }`.

Rules:
- `birth_date` must be a real calendar date in the form `YYYY-MM-DD`, with a year from 1900 to 2100 inclusive. Otherwise fail with `"invalid date"`.
- "Today" is the UTC calendar date of `time.now_ms()`. Use UTC only.
- Compute day numbers as `(UTC midnight milliseconds) / 86400000`: the number of days since 1970-01-01 (equivalent to `Date.UTC(year, month - 1, day) / 86400000`).
- The next birthday is the next occurrence of the birth month and day, counting today: this year's date if it is today or later, otherwise next year's.
- A Feb 29 birthday is treated as March 1 in non-leap years. In leap years it is February 29.
- Return the number of days from today to that next birthday. Return 0 when today is the birthday.
- The birth year itself only matters for validation.
- Read the current time only through `time.now_ms()`.

Examples:
- `time.now_ms()` at `2026-06-15T12:00:00Z`, `"1990-06-15"` -> `0`
- `time.now_ms()` at `2026-06-16T00:00:00Z`, `"1990-06-15"` -> `364`
- `time.now_ms()` at `2026-12-31T23:59:59Z`, `"2000-01-01"` -> `1`
- `time.now_ms()` at `2025-03-01T00:00:00Z`, `"2004-02-29"` -> `0`
- `time.now_ms()` at `2025-02-28T00:00:00Z`, `"2004-02-29"` -> `1`
- `time.now_ms()` at `2024-02-28T00:00:00Z`, `"2004-02-29"` -> `1`
- `time.now_ms()` at `2024-03-01T00:00:00Z`, `"2004-02-29"` -> `365`

## Kriv translation notes

- The TypeScript `Clock` parameter is replaced by the `time` capability: the function declares `needs { time }` and reads `time.now_ms()`.
- The TypeScript `Date.UTC` / `Date` calendar math is translated to pure `Int` arithmetic over UTC day numbers.
