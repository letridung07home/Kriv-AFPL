# Build an index of note files

Implement these types and function:

```kriv
type NoteEntry = { name: String, lines: Int }

fn build_notes_index(dir: String, output_path: String) -> [NoteEntry] needs { fs }
```

Rules:
- Call `fs.list(dir)`. Consider only names that end with `.txt` (exact lowercase); ignore every other name. Sort the kept names in ascending scalar order.
- For each kept name, in sorted order, call `fs.read_text(dir + "/" + name)`. If it returns `null`, fail with `"file missing"` and do not write the output.
- Count lines in the text: an empty string has 0 lines. Otherwise split on `\n`, remove one trailing `\r` from each line, and if the text ends with `\n`, drop the final empty element; the number of remaining elements is the line count.
- Build entries `{ name, lines }` in sorted name order.
- Write `output_path` once with one line per entry: `name + " " + str.from_int(lines)`, joined with `"\n"`, plus a trailing `"\n"`. If there are no `.txt` files, write the empty string `""`.
- Return the entries in sorted name order.
- Use `fs.list(dir) -> [String]` (sorted file names), `fs.read_text(path) -> String | Null`, `fs.write_text(path, text)` with `needs { fs }`. An fs call failure (for example a missing output folder) propagates as a runtime error.

Example: names `["b.txt", "a.md", "a.txt"]`, `a.txt` = `"one\ntwo\n"`, `b.txt` = `""`:
- entries: `[NoteEntry { name: "a.txt", lines: 2 }, NoteEntry { name: "b.txt", lines: 0 }]`
- output text: `"a.txt 2\nb.txt 0\n"`

## Kriv translation notes

- The TypeScript baseline passes a `FileSystem` interface. The Kriv version calls `fs.list`, `fs.read_text` and `fs.write_text` with `needs { fs }`; tests write files with `fake.file` using relative paths (`notes/a.txt`, `notes/index.txt`).
- `fs.list` already returns names sorted by scalar order, so the Kriv test does not re-check an unsorted list from the file system; it still checks that non-`.txt` names are skipped and entries are sorted.
- The Kriv fake file system has no write-call log, so tests check the written text with `fs.read_text` and `fs.exists` instead of counting writes. The missing-output-folder test uses the fake file system's `"io error: no such folder missing"` failure.
- To test a listed file whose `fs.read_text` returns `null`, the test uses `fake.missing_file("notes/missing.txt")`: the name appears in `fs.list`, `fs.read_text` returns `null`, and `fs.exists` is `false`. Both the TypeScript and Kriv suites cover this path in the test "fails when a listed file cannot be read".
