# Wrap words to a line width

Implement `fn wrap_text(text: String, width: Int) -> [String]`.

Rules:
- `width` must be a positive `Int`. Otherwise fail with `"invalid width"`.
- Split `text` into words. A word is a maximal run of characters that are not whitespace; whitespace is space, tab, line feed and carriage return. Runs of whitespace collapse to one separator. If there are no words, return an empty list.
- Pack words greedily into lines, in order:
  - Put the first word on a new line.
  - Put the next word on the current line when `current.len + 1 + word.len <= width` (the `1` is the single space between words).
  - Otherwise start a new line with that word.
- Never split a word. A word longer than `width` stays alone on its line.
- Return the lines without trailing spaces.
- The function is pure.

Example with `width = 10` and text `"the quick brown fox jumps over the lazy dog"`:
- `"the quick"` (length 9; adding `"brown"` would make 15)
- `"brown fox"` (9; adding `"jumps"` would make 15)
- `"jumps over"` (10)
- `"the lazy"` (8; adding `"dog"` would make 12)
- `"dog"`

Result: `["the quick", "brown fox", "jumps over", "the lazy", "dog"]`.

## Kriv translation notes

- `Int` has no non-integer values, so the TypeScript check for `2.5` is omitted; the non-positive checks keep the same `"invalid width"` failure.
- `text[i]` returns a one-character `String`; words and lines are built with `+` and `List.join(" ")`.
