export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}

export async function summarizeLog(
  fs: FileSystem,
  inputPath: string,
  outputPath: string,
): Promise<Record<string, number>> {
  const text = await fs.readText(inputPath);
  if (text === null) {
    throw new Error("log not found");
  }
  let info = 0;
  let warn = 0;
  let error = 0;
  for (const line of text.split(/\r?\n/)) {
    if (line.trim() === "") {
      continue;
    }
    const match = /^(\S+)(\s+)(.*)$/.exec(line);
    if (!match) {
      throw new Error("invalid log line");
    }
    const level = match[1];
    const message = match[3].trim();
    if (message === "") {
      throw new Error("invalid log line");
    }
    if (level === "INFO") {
      info += 1;
    } else if (level === "WARN") {
      warn += 1;
    } else if (level === "ERROR") {
      error += 1;
    } else {
      throw new Error("invalid log line");
    }
  }
  const summary = { INFO: info, WARN: warn, ERROR: error };
  await fs.writeText(outputPath, JSON.stringify(summary, null, 2) + "\n");
  return summary;
}
