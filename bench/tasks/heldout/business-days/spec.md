# Add business days to a date

Implement `addBusinessDays(date: string, days: number): string`.

Rules:
- `date` must be a real calendar date in the form `YYYY-MM-DD`: exactly 4 digits for the year (`0001` to `9999`), 2 digits for the month (`01` to `12`), and 2 digits for the day (valid for that month and year). Leap years follow the Gregorian calendar (divisible by 4, except centuries not divisible by 400). Otherwise throw `new Error("invalid date")`.
- `days` must be a non-negative integer; otherwise throw `new Error("invalid days")`.
- Start from `date`. Repeat `days` times: move one calendar day forward, then keep moving one calendar day forward while the date is a Saturday or Sunday (weekend days do not count toward `days`).
- Return the resulting date in `YYYY-MM-DD` form.
- `days = 0` returns `date` unchanged, even when `date` is a weekend.

Examples:
- `addBusinessDays("2024-01-05", 1)` -> `"2024-01-08"` (Friday to Monday)
- `addBusinessDays("2024-01-06", 1)` -> `"2024-01-08"` (Saturday to Monday)
- `addBusinessDays("2024-02-28", 2)` -> `"2024-03-01"` (leap year)
- `addBusinessDays("2024-01-06", 0)` -> `"2024-01-06"`

The function is pure.
