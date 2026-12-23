export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
  list(dir: string): Promise<string[]>;
}

export interface LogSummary {
  files: number;
  entries: number;
  skipped: number;
  debug: number;
  info: number;
  warn: number;
  error: number;
}

export async function summarizeLogs(
  _fs: FileSystem,
  _dir: string,
  _outputPath: string,
): Promise<LogSummary> {
  void _fs;
  void _dir;
  void _outputPath;
  return { files: 0, entries: 0, skipped: 0, debug: 0, info: 0, warn: 0, error: 0 };
}
