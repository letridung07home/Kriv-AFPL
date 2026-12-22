# Format a duration

Implement `fn format_duration(total_seconds: Int) -> String`.

Rules:
- `total_seconds` must be a non-negative `Int`. A negative value fails with `"invalid seconds"`.
- Convert the duration using:
  - 1 day = 86,400 seconds
  - 1 hour = 3,600 seconds
  - 1 minute = 60 seconds
- Build the result from the units `d`, `h`, `m` and `s`, largest first. Write each non-zero unit as its value followed by the unit letter (`"2d"`, `"3h"`, `"4m"`, `"5s"`), with one space between parts. Omit zero units.
- If the duration is zero, return `"0s"`.
- The function is pure.

Examples:
- `0` -> `"0s"`
- `59` -> `"59s"`
- `60` -> `"1m"`
- `3600` -> `"1h"`
- `3661` -> `"1h 1m 1s"`
- `3660` -> `"1h 1m"`
- `3601` -> `"1h 1s"`
- `90061` -> `"1d 1h 1m 1s"`

## Kriv translation notes

- `Int` has no non-integer values, so the TypeScript checks for non-integers (`1.5`, `NaN`, `Infinity`) are omitted; the negative-value checks keep the same `"invalid seconds"` failure.
- `str.from_int` formats each unit value.
