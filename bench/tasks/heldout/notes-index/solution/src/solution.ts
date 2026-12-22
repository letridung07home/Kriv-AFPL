export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
  list(dir: string): Promise<string[]>;
}

export interface NoteEntry {
  name: string;
  lines: number;
}

function countLines(text: string): number {
  if (text.length === 0) {
    return 0;
  }
  const parts = text.split("\n");
  for (let i = 0; i < parts.length; i += 1) {
    const line = parts[i];
    if (line.endsWith("\r")) {
      parts[i] = line.slice(0, line.length - 1);
    }
  }
  let count = parts.length;
  if (parts[count - 1] === "") {
    count -= 1;
  }
  return count;
}

export async function buildNotesIndex(
  fs: FileSystem,
  dir: string,
  outputPath: string,
): Promise<NoteEntry[]> {
  const names = (await fs.list(dir)).filter((name) => name.endsWith(".txt")).sort();
  const entries: NoteEntry[] = [];
  for (const name of names) {
    const text = await fs.readText(dir + "/" + name);
    if (text === null) {
      throw new Error("file missing");
    }
    entries.push({ name, lines: countLines(text) });
  }
  const text = entries.map((entry) => `${entry.name} ${entry.lines}`).join("\n");
  await fs.writeText(outputPath, entries.length === 0 ? "" : text + "\n");
  return entries;
}
