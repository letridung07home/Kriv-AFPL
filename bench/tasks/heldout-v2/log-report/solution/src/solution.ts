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

function isDigit(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

function allDigits(line: string, start: number, end: number): boolean {
  for (let i = start; i < end; i += 1) {
    if (!isDigit(line[i])) {
      return false;
    }
  }
  return true;
}

function twoDigits(line: string, start: number): number {
  return (line.charCodeAt(start) - 48) * 10 + (line.charCodeAt(start + 1) - 48);
}

function validTimestamp(line: string): boolean {
  if (line.length < 20) return false;
  if (!allDigits(line, 0, 4)) return false;
  if (line[4] !== "-") return false;
  if (!allDigits(line, 5, 7)) return false;
  if (line[7] !== "-") return false;
  if (!allDigits(line, 8, 10)) return false;
  if (line[10] !== "T") return false;
  if (!allDigits(line, 11, 13)) return false;
  if (line[13] !== ":") return false;
  if (!allDigits(line, 14, 16)) return false;
  if (line[16] !== ":") return false;
  if (!allDigits(line, 17, 19)) return false;
  if (line[19] !== "Z") return false;
  const month = twoDigits(line, 5);
  if (month < 1 || month > 12) return false;
  const day = twoDigits(line, 8);
  if (day < 1 || day > 31) return false;
  const hour = twoDigits(line, 11);
  if (hour > 23) return false;
  const minute = twoDigits(line, 14);
  if (minute > 59) return false;
  const second = twoDigits(line, 17);
  if (second > 59) return false;
  return true;
}

function levelOf(line: string): string | null {
  if (line.includes("\r")) return null;
  if (!validTimestamp(line)) return null;
  if (line[20] !== " ") return null;
  const rest = line.slice(21);
  const sep = rest.indexOf(" ");
  if (sep <= 0) return null;
  const level = rest.slice(0, sep);
  const message = rest.slice(sep + 1);
  if (message.length === 0) return null;
  if (level === "DEBUG" || level === "INFO" || level === "WARN" || level === "ERROR") {
    return level;
  }
  return null;
}

function linesOf(text: string): string[] {
  if (text.length === 0) return [];
  const lines = text.split("\n");
  if (text.endsWith("\n")) lines.pop();
  return lines;
}

export async function summarizeLogs(
  fs: FileSystem,
  dir: string,
  outputPath: string,
): Promise<LogSummary> {
  const names = (await fs.list(dir)).filter((name) => name.endsWith(".log")).sort();
  if (names.length === 0) {
    throw new Error("no log files");
  }
  const summary: LogSummary = {
    files: names.length,
    entries: 0,
    skipped: 0,
    debug: 0,
    info: 0,
    warn: 0,
    error: 0,
  };
  for (const name of names) {
    const text = await fs.readText(dir + "/" + name);
    if (text === null) {
      throw new Error("missing file");
    }
    for (const line of linesOf(text)) {
      const level = levelOf(line);
      if (level === null) {
        summary.skipped += 1;
        continue;
      }
      summary.entries += 1;
      if (level === "DEBUG") summary.debug += 1;
      else if (level === "INFO") summary.info += 1;
      else if (level === "WARN") summary.warn += 1;
      else summary.error += 1;
    }
  }
  const output =
    "{\"files\":" + summary.files +
    ",\"entries\":" + summary.entries +
    ",\"skipped\":" + summary.skipped +
    ",\"levels\":{\"debug\":" + summary.debug +
    ",\"info\":" + summary.info +
    ",\"warn\":" + summary.warn +
    ",\"error\":" + summary.error +
    "}}\n";
  await fs.writeText(outputPath, output);
  return summary;
}
