# Add business days to a date

Implement `fn add_business_days(date: String, days: Int) -> String`.

Rules:
- `date` must be a real calendar date in the form `YYYY-MM-DD`: exactly 4 digits for the year (`0001` to `9999`), 2 digits for the month (`01` to `12`), and 2 digits for the day (valid for that month and year). Leap years follow the Gregorian calendar (divisible by 4, except centuries not divisible by 400). Otherwise fail with `"invalid date"`.
- `days` must be non-negative; otherwise fail with `"invalid days"`.
- Start from `date`. Repeat `days` times: move one calendar day forward, then keep moving one calendar day forward while the date is a Saturday or Sunday (weekend days do not count toward `days`).
- Return the resulting date in `YYYY-MM-DD` form.
- `days = 0` returns `date` unchanged, even when `date` is a weekend.

Examples:
- `add_business_days("2024-01-05", 1)` -> `"2024-01-08"` (Friday to Monday)
- `add_business_days("2024-01-06", 1)` -> `"2024-01-08"` (Saturday to Monday)
- `add_business_days("2024-02-28", 2)` -> `"2024-03-01"` (leap year)
- `add_business_days("2024-01-06", 0)` -> `"2024-01-06"`

The function is pure. UTC dates are not needed; only the calendar weekday matters.

## Kriv translation notes

- `Int` has no non-integer values, so the TypeScript test case `days = 1.5` has no Kriv form and is omitted; the negative-`days` case stays.
- Kriv has no regular expressions; the date format is checked by length, fixed `-` positions, and digit checks.
- Strings are indexed by scalar; `date[4]`, `date[7]`, and `slice` are safe after the length check.
