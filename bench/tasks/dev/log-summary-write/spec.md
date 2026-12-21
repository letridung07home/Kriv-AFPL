# Summarize an access log to a file

Implement these functions and types:

```ts
export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}
export async function summarizeLog(
  fs: FileSystem,
  inputPath: string,
  outputPath: string,
): Promise<Record<string, number>>;
```

Rules:
- Call `fs.readText(inputPath)`. If it returns `null`, throw `new Error("log not found")` and do not write.
- Split the text into lines. A line that is empty or contains only whitespace is ignored.
- Each other line must have this form: a level token (`INFO`, `WARN`, or `ERROR`, exact uppercase) at the start of the line, then at least one whitespace character, then a non-empty message. The message text is not stored. Any other non-empty line is invalid: throw `new Error("invalid log line")` and do not write the output file.
- Count valid lines per level.
- Return an object with keys in the order `INFO`, `WARN`, `ERROR`; include all three keys, using 0 for missing levels.
- Write to `outputPath` exactly `JSON.stringify(summary, null, 2) + "\n"` with the keys in the order `INFO`, `WARN`, `ERROR`:
  ```
  {
    "INFO": <n>,
    "WARN": <n>,
    "ERROR": <n>
  }
  ```
  with a trailing newline. Write the file once.

The file system is reached only through the `FileSystem` argument. The function is async.
