export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}
export interface Config {
  host: string;
  port: number;
  debug: boolean;
}

const DEFAULTS: Config = { host: "localhost", port: 8080, debug: false };

export async function readConfig(fs: FileSystem, path: string): Promise<Config> {
  const text = await fs.readText(path);
  if (text === null) {
    return { host: DEFAULTS.host, port: DEFAULTS.port, debug: DEFAULTS.debug };
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new Error("invalid config");
  }
  if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error("invalid config");
  }
  const obj = parsed as Record<string, unknown>;
  let host = DEFAULTS.host;
  let port = DEFAULTS.port;
  let debug = DEFAULTS.debug;
  if (Object.prototype.hasOwnProperty.call(obj, "host")) {
    if (typeof obj.host !== "string") {
      throw new Error("invalid config");
    }
    host = obj.host;
  }
  if (Object.prototype.hasOwnProperty.call(obj, "port")) {
    const value = obj.port;
    if (typeof value !== "number" || !Number.isInteger(value) || value < 1 || value > 65535) {
      throw new Error("invalid config");
    }
    port = value;
  }
  if (Object.prototype.hasOwnProperty.call(obj, "debug")) {
    if (typeof obj.debug !== "boolean") {
      throw new Error("invalid config");
    }
    debug = obj.debug;
  }
  return { host, port, debug };
}
