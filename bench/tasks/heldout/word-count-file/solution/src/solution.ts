export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}

function isWordChar(ch: string): boolean {
  return /[A-Za-z0-9]/.test(ch);
}

export async function writeWordCounts(
  fs: FileSystem,
  inputPath: string,
  outputPath: string,
): Promise<Record<string, number>> {
  const text = await fs.readText(inputPath);
  if (text === null) {
    throw new Error("file not found");
  }
  const counts = new Map<string, number>();
  let current = "";
  for (const ch of text) {
    if (isWordChar(ch)) {
      current += ch.toLowerCase();
    } else if (current.length > 0) {
      counts.set(current, (counts.get(current) ?? 0) + 1);
      current = "";
    }
  }
  if (current.length > 0) {
    counts.set(current, (counts.get(current) ?? 0) + 1);
  }
  const words = [...counts.keys()].sort();
  const result: Record<string, number> = {};
  const lines: string[] = [];
  for (const word of words) {
    const count = counts.get(word) as number;
    result[word] = count;
    lines.push(`${word}: ${count}`);
  }
  const output = lines.length === 0 ? "" : lines.join("\n") + "\n";
  await fs.writeText(outputPath, output);
  return result;
}
