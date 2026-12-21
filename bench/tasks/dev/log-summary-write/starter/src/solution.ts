export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}

export async function summarizeLog(
  fs: FileSystem,
  inputPath: string,
  outputPath: string,
): Promise<Record<string, number>> {
  void fs;
  void inputPath;
  void outputPath;
  return { INFO: 0, WARN: 0, ERROR: 0 };
}
