# Count words from a file

Implement this function:

```kriv
fn write_word_counts(input_path: String, output_path: String) -> Map<Int> needs { fs }
```

Rules:
- A word is a maximal run of ASCII letters and digits (`A-Z`, `a-z`, `0-9`). Every other character is a separator.
- Lowercase each word (ASCII) before counting.
- Call `fs.read_text(input_path)`. If it returns `null`, fail with `"file not found"` and do not write.
- Sort the distinct words in ascending scalar order.
- Write to `output_path` exactly one line per word in that order: `word: count`, joined with `"\n"` and followed by one trailing `"\n"`. If there are no words, write the empty string `""`. Write once.
- Return a `Map<Int>` whose keys were inserted in that same sorted order, with their counts.

Use `fs.read_text(path) -> String | Null` and `fs.write_text(path, text)` with `needs { fs }`.

## Kriv translation notes

- The TypeScript baseline passes a `FileSystem` interface. The Kriv version calls `fs.read_text` and `fs.write_text` with `needs { fs }`; tests write input files with `fake.file` and read the output with `fs.read_text` / `fs.exists`.
- File-system paths are relative with `/`: tests use `"logs/words.txt"` and `"logs/counts.txt"` instead of `"/logs/words.txt"` and `"/logs/counts.txt"`.
- The Kriv fake file system has no write-call log. Checks of the write log become checks of the written text and `fs.exists(output_path)` (false on failure paths).
- The TypeScript return type is `Record<string, number>` with keys in sorted order; the Kriv return type is `Map<Int>` built in sorted key order, checked with `.keys()`.
