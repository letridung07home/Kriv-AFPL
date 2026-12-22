# Build an index of note files

Implement these functions and types:

```ts
export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
  list(dir: string): Promise<string[]>;
}
export interface NoteEntry {
  name: string;
  lines: number;
}
export async function buildNotesIndex(
  fs: FileSystem,
  dir: string,
  outputPath: string,
): Promise<NoteEntry[]>;
```

Rules:
- Call `fs.list(dir)`. Consider only names that end with `.txt` (exact lowercase); ignore every other name. Sort the kept names in ascending scalar order.
- For each kept name, in sorted order, call `fs.readText(dir + "/" + name)`. If it returns `null`, throw `new Error("file missing")` and do not write the output.
- Count lines in the text: an empty string has 0 lines. Otherwise split on `\n`, remove one trailing `\r` from each line, and if the text ends with `\n`, drop the final empty element; the number of remaining elements is the line count.
- Build entries `{ name, lines }` in sorted name order.
- Write `outputPath` once with one line per entry: `name + " " + lines`, joined with `"\n"`, plus a trailing `"\n"`. If there are no `.txt` files, write the empty string `""`.
- Return the entries in sorted name order.
- An error from a file system call propagates to the caller.
- The file system is reached only through the `FileSystem` argument. The function is async.

Example: names `["b.txt", "a.md", "a.txt"]`, `a.txt` = `"one\ntwo\n"`, `b.txt` = `""`:
- entries: `[{ name: "a.txt", lines: 2 }, { name: "b.txt", lines: 0 }]`
- output text: `"a.txt 2\nb.txt 0\n"`
