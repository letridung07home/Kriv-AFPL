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
  _fs: FileSystem,
  _dir: string,
  _outputPath: string,
): Promise<NoteEntry[]> {
  return [];
}
