# Summarize log files into a JSON report

Implement this type and function:

```kriv
type LogSummary = { files: Int, entries: Int, skipped: Int, debug: Int, info: Int, warn: Int, error: Int }

fn summarize_logs(dir: String, output_path: String) -> LogSummary needs { fs }
```

Rules:
- Call `fs.list(dir)`. Keep only names that end with `.log` (exact lowercase); ignore every other name. Sort the kept names in ascending scalar order.
- If there are no `.log` names, fail with `"no log files"` and do not call `fs.write_text`.
- For each kept name, in sorted order, call `fs.read_text(dir + "/" + name)`. If it returns `null`, fail with `"missing file"` and do not write the output.
- Split each file's text into lines: an empty string has 0 lines. Otherwise split on `\n`, and if the text ends with `\n`, drop the final empty element (a trailing newline ends the last line, it is not an extra line). Keep every other line, including empty lines.
- A line that contains a carriage return (`\r`) is malformed. This makes CRLF line endings malformed.
- Every other line is valid only when it has this exact shape: a timestamp `YYYY-MM-DDTHH:MM:SSZ`, one space, a level, one space, then a non-empty message.
  - The timestamp is exactly 20 characters: 4 digits, `-`, 2 digits, `-`, 2 digits, `T`, 2 digits, `:`, 2 digits, `:`, 2 digits, `Z`. All digit positions must be ASCII digits `0`-`9`. Month must be `01`-`12`, day `01`-`31`, hour `00`-`23`, minute `00`-`59`, second `00`-`59`.
  - The level is one of `DEBUG`, `INFO`, `WARN`, `ERROR` (exact uppercase). It starts right after the single space that follows the timestamp, and ends at the next space. That next space must exist.
  - The message is everything after the space that ends the level. It must be non-empty, may contain any characters (except `\r`, rejected above), including spaces, and keeps its exact text (leading and trailing spaces in the message are allowed).
  - There is no trimming of the line: it must start with the timestamp at position 0.
- Every line that is not valid is counted in `skipped`. Every valid line increments `entries` and the counter for its level.
- `files` is the number of `.log` files read.
- Write `output_path` exactly once with this compact JSON text and a trailing newline, with this key order and all four level keys always present:
  `{"files":<f>,"entries":<e>,"skipped":<s>,"levels":{"debug":<d>,"info":<i>,"warn":<w>,"error":<r>}}`
  followed by `\n`. Integers are decimal with no leading zeros.
- Return the summary struct.
- A file system failure propagates to the caller.

Example: one file `app.log` with text `"2024-01-02T03:04:05Z INFO started\nbad line\n"`:
- summary: `LogSummary { files: 1, entries: 1, skipped: 1, debug: 0, info: 1, warn: 0, error: 0 }`
- output text: `{"files":1,"entries":1,"skipped":1,"levels":{"debug":0,"info":1,"warn":0,"error":0}}\n`

## Kriv translation notes

- The TypeScript baseline passes a `FileSystem` interface. Kriv v0 uses the `fs` capability: `summarize_logs` declares `needs { fs }` and calls `fs.list`, `fs.read_text`, and `fs.write_text` with relative paths.
- Tests create files with `fake.file` and read the output with `fs.read_text`; listed files whose read returns `null` use `fake.missing_file`.
- Strings are indexed by scalar and `String.len` counts scalars; timestamps and level names are ASCII, so length and index checks are the same as in TypeScript. `str.from_int` renders the counts in the output text.
