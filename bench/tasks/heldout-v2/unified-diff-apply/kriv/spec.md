# Apply a unified diff to text

Implement `fn apply_unified_diff(original: String, patch: String) -> String` (pure).

The function applies a unified diff to `original` and returns the new text.

## Text model

- Text uses LF (`\n`) only. `\r` is an ordinary character, not a line break.
- Split text into lines as follows: an empty string has 0 lines and no trailing newline. Otherwise split on `\n`; if the text ends with `\n`, the final empty piece is not a line and the text has a trailing newline. Examples: `""` -> 0 lines; `"a"` -> `["a"]`, no trailing newline; `"a\n"` -> `["a"]`, trailing newline; `"a\n\n"` -> `["a", ""]`, trailing newline; `"\n"` -> `[""]`, trailing newline.
- The last line of a non-empty text has no trailing newline only when the text does not end with `\n`.

## Patch format

A patch is split into lines with the same rule. Empty lines (`""`) in a patch are ignored everywhere; they do not count as body lines. A patch with no hunks (including `""`, blank lines only, or only file headers) returns `original` unchanged.

Before the first hunk, the patch may have one optional file header pair: a line starting with `"--- "` immediately followed by a line starting with `"+++ "`. Their text is ignored. A `"--- "` line without a following `"+++ "` line, a `"+++ "` line without a preceding `"--- "` line, more than one header pair, or header lines after a hunk make the patch invalid (`fail "invalid patch"`).

After the headers, the patch has one or more hunks. Each hunk starts with a header line:

```
@@ -<oldStart>[,<oldCount>] +<newStart>[,<newCount>] @@[ <section text>]
```

- Every number is a non-negative decimal integer with no leading zeros, unless the number is exactly `0`.
- `oldCount` and `newCount` default to `1` when omitted. A count of `0` is allowed.
- `@@` must be followed by the end of the line or by one space and any section text (the section text is ignored). The header must match this shape exactly; any other text on the header line makes the patch invalid.
- Hunk body lines follow, up to the next hunk header (a line whose first character is `@`) or the end of the patch. A body line starts with:
  - `' '` (space): a context line; its text is the rest of the line.
  - `'-'`: a deletion line; its text is the rest of the line.
  - `'+'`: an addition line; its text is the rest of the line.
- Any other body line is invalid (`"invalid patch"`), including an empty line that is not ignored (empty lines are ignored before this check).
- The number of old-side lines (`' '` and `'-'` lines) in a hunk must equal `oldCount`, and the number of new-side lines (`' '` and `'+'` lines) must equal `newCount`. A mismatch makes the patch invalid.
- A line that is exactly `\ No newline at end of file` is a marker for the preceding body line in the same hunk. A marker with no preceding body line, a second marker for the same line, or a marker after a marker makes the patch invalid.
  - If the marked line is a context or deletion line, the marker applies to its old-side line. It must be the last old-side (`' '` or `'-'`) line in that hunk; otherwise the patch is invalid.
  - If the marked line is a context or addition line, the marker applies to its new-side line. It must be the last new-side (`' '` or `'+'`) line in that hunk; otherwise the patch is invalid.

All format checks above run before any hunk is applied; a format problem always fails with `"invalid patch"`.

## Applying hunks

- Every original line has a "no newline" flag, `true` only for the last line of a non-empty original that does not end with `\n`.
- For a hunk, the zero-based starting index in the original lines is `oldStart - 1` when `oldCount > 0`, and `oldStart` when `oldCount == 0` (so `-0,0` inserts before the first line, `-1,0` inserts after line 1, and `-2,0` inserts after line 2).
- Hunks are checked and applied in patch order. For each hunk:
  1. Range check: the starting index must be non-negative and `start + oldCount` must not exceed the original line count, else fail with `"hunk out of range"`.
  2. Order check: `start` must be at least the end index (`start + oldCount`) of the previous hunk (0 for the first hunk), else fail with `"overlapping hunks"`. Two zero-count hunks at the same index are allowed and apply in patch order.
  3. Old-line check: the hunk's old-side lines, in order, must match the original lines at the start index. The text must be equal, and the marker state must match the original line's "no newline" flag: a marker means the old line must be the last original line of an original without a trailing newline; no marker means the old line must not be that line. If the text differs, or the marker state differs on the last original line, fail with `"context mismatch at line <n>"` where `<n>` is the 1-based original line number (`start + k + 1`). A marker on an old-side line that is not the last original line fails with `"invalid patch"`. Text mismatch is checked before marker state for that line.
- Build the output lines by copying untouched original lines and replacing each hunk's old lines with its new-side lines (context and addition lines, in order). Each new-side line has a "no newline" flag set only when its marker applies to it; untouched original lines keep their original flag.
- The `newStart` value is parsed and validated as a non-negative integer but does not change the result.
- After all hunks are applied, a "no newline" flag on any output line other than the final output line makes the patch invalid (`"invalid patch"`). This can happen, for example, when a marked addition is followed by more original lines.
- Render the output: 0 output lines -> `""`. Otherwise join the line texts with `"\n"`; add a final `"\n"` unless the final output line has the "no newline" flag.

## Examples

- `apply_unified_diff("one\ntwo\nthree\n", "@@ -2 +2 @@\n-two\n+TWO\n")` -> `"one\nTWO\nthree\n"`.
- `apply_unified_diff("a\n", "@@ -0,0 +1 @@\n+first\n")` -> `"first\na\n"`.
- `apply_unified_diff("a\nb", "@@ -2 +2 @@\n-b\n\\ No newline at end of file\n+B\n\\ No newline at end of file\n")` -> `"a\nB"` (no trailing newline).
- `apply_unified_diff("a\nb", "@@ -1 +1 @@\n-a\n+A\n")` -> `"A\nb"` (the untouched last line keeps no trailing newline).
- `apply_unified_diff("a\nb\n", "@@ -3 +3 @@\n-x\n+y\n")` fails with `"hunk out of range"`.
- `apply_unified_diff("a\nb\n", "@@ -2 +2 @@\n-X\n+Y\n")` fails with `"context mismatch at line 2"`.

## Kriv translation notes

- Kriv uses `fail "<message>"` for errors and `expect_fail call, "<message>"` in tests; the TypeScript tests use `assert.throws`.
- Kriv has no `while` loops, so bounded `for` ranges with `break` and `continue` drive the parser loops.
- Lists are mutable shared handles, so the parser writes body lines and markers through list and struct handles.
- The tests have the same names and cases as the TypeScript tests, with the same patch strings.
