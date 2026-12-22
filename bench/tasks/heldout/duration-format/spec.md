# Format a duration

Implement:

```ts
export function formatDuration(totalSeconds: number): string;
```

Rules:
- `totalSeconds` must be a non-negative integer. Otherwise throw `new Error("invalid seconds")`.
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
