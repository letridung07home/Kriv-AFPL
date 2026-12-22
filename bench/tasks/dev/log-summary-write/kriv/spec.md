# Summarize an access log to a file

Implement this function:

```kriv
fn summarize_log(input_path: String, output_path: String) -> Map<Int> needs { fs }
```

Rules:
- Call `fs.read_text(input_path)`. If it returns `null`, fail with `"log not found"` and do not write.
- Split the text into lines (split on `"\n"`; ignore a trailing `"\r"` on a line so CRLF input works). A line that is empty or contains only whitespace is ignored.
- Each other line must have this form: a level token (`INFO`, `WARN`, or `ERROR`, exact uppercase) at the start of the line, then at least one whitespace character (space or tab), then a non-empty message. The message text is not stored. Any other non-empty line is invalid: fail with `"invalid log line"` and do not write the output file.
- Count valid lines per level.
- Return a `Map<Int>` with keys in the order `INFO`, `WARN`, `ERROR`; include all three keys, using 0 for missing levels.
- Write to `output_path` exactly `json.stringify(doc, 2) + "\n"` where `doc` is `Json.Obj({ "INFO": Json.Int(info), "WARN": Json.Int(warn), "ERROR": Json.Int(error) })`. This gives the keys in the order `INFO`, `WARN`, `ERROR`:
  ```
  {
    "INFO": <n>,
    "WARN": <n>,
    "ERROR": <n>
  }
  ```
  with a trailing newline. Write the file once.

Use `fs.read_text(path) -> String | Null` and `fs.write_text(path, text)` with `needs { fs }`. Validate every line before writing anything, so an invalid log leaves no output file.

## Kriv translation notes

- The TypeScript baseline passes a `FileSystem` interface. The Kriv version calls `fs.read_text` and `fs.write_text` with `needs { fs }`; tests write input files with `fake.file` and read the output with `fs.read_text` / `fs.exists`.
- File-system paths are relative with `/`: tests use `"logs/access.log"` and `"logs/summary.json"` instead of `"/logs/access.log"` and `"/logs/summary.json"`.
- The Kriv fake file system has no write-call log. The "wrote exactly once to the output path" checks become checks of the written text and `fs.exists(output_path)` (false on failure paths); the check of the write log is dropped.
