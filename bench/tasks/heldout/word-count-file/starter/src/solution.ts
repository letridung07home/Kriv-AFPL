export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}

export async function writeWordCounts(
  fs: FileSystem,
  inputPath: string,
  outputPath: string,
): Promise<Record<string, number>> {
  return {};
}
