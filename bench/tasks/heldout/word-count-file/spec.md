# Count words from a file

Implement these functions and types:

```ts
export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}
export async function writeWordCounts(
  fs: FileSystem,
  inputPath: string,
  outputPath: string,
): Promise<Record<string, number>>;
```

Rules:
- A word is a maximal run of ASCII letters and digits (`A-Z`, `a-z`, `0-9`). Every other character is a separator.
- Lowercase each word (ASCII) before counting.
- Call `fs.readText(inputPath)`. If it returns `null`, throw `new Error("file not found")` and do not write.
- Sort the distinct words in ascending scalar order.
- Write to `outputPath` exactly one line per word in that order: `word: count`, joined with `"\n"` and followed by one trailing `"\n"`. If there are no words, write the empty string `""`. Write once.
- Return an object whose keys are the words in the same sorted order, with their counts.

The file system is reached only through the `FileSystem` argument. The function is async.
