export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}
export interface Config {
  host: string;
  port: number;
  debug: boolean;
}

export async function readConfig(fs: FileSystem, path: string): Promise<Config> {
  void fs;
  void path;
  return { host: "localhost", port: 8080, debug: false };
}
