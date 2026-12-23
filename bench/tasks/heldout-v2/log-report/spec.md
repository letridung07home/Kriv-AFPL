# Summarize log files into a JSON report

Implement these types and function:

```ts
export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
  list(dir: string): Promise<string[]>;
}
export interface LogSummary {
  files: number;
  entries: number;
  skipped: number;
  debug: number;
  info: number;
  warn: number;
  error: number;
}
export async function summarizeLogs(
  fs: FileSystem,
  dir: string,
  outputPath: string,
): Promise<LogSummary>;
```

Rules:
- Call `fs.list(dir)`. Keep only names that end with `.log` (exact lowercase); ignore every other name. Sort the kept names in ascending scalar order.
- If there are no `.log` names, throw `new Error("no log files")` and do not call `fs.writeText`.
- For each kept name, in sorted order, call `fs.readText(dir + "/" + name)`. If it returns `null`, throw `new Error("missing file")` and do not write the output.
- Split each file's text into lines: an empty string has 0 lines. Otherwise split on `\n`, and if the text ends with `\n`, drop the final empty element (a trailing newline ends the last line, it is not an extra line). Keep every other line, including empty lines.
- A line that contains a carriage return (`\r`) is malformed. This makes CRLF line endings malformed.
- Every other line is valid only when it has this exact shape: a timestamp `YYYY-MM-DDTHH:MM:SSZ`, one space, a level, one space, then a non-empty message.
  - The timestamp is exactly 20 characters: 4 digits, `-`, 2 digits, `-`, 2 digits, `T`, 2 digits, `:`, 2 digits, `:`, 2 digits, `Z`. All digit positions must be ASCII digits `0`-`9`. Month must be `01`-`12`, day `01`-`31`, hour `00`-`23`, minute `00`-`59`, second `00`-`59`.
  - The level is one of `DEBUG`, `INFO`, `WARN`, `ERROR` (exact uppercase). It starts right after the single space that follows the timestamp, and ends at the next space. That next space must exist.
  - The message is everything after the space that ends the level. It must be non-empty, may contain any characters (except `\r`, rejected above), including spaces, and keeps its exact text (leading and trailing spaces in the message are allowed).
  - There is no trimming of the line: it must start with the timestamp at position 0.
- Every line that is not valid is counted in `skipped`. Every valid line increments `entries` and the counter for its level.
- `files` is the number of `.log` files read.
- Write `outputPath` exactly once with this compact JSON text and a trailing newline, with this key order and all four level keys always present:
  `{"files":<f>,"entries":<e>,"skipped":<s>,"levels":{"debug":<d>,"info":<i>,"warn":<w>,"error":<r>}}`
  followed by `\n`. Integers are decimal with no leading zeros.
- Return the summary object.
- An error from a file system call propagates to the caller. The function is async.

Example: one file `app.log` with text `"2024-01-02T03:04:05Z INFO started\nbad line\n"`:
- summary: `{ files: 1, entries: 1, skipped: 1, debug: 0, info: 1, warn: 0, error: 0 }`
- output text: `{"files":1,"entries":1,"skipped":1,"levels":{"debug":0,"info":1,"warn":0,"error":0}}\n`
