interface IniEntry {
  section: string;
  key: string;
  value: string;
}

interface IniData {
  sections: string[];
  entries: IniEntry[];
}

function isNameChar(ch: string, upper: boolean): boolean {
  if (ch >= "a" && ch <= "z") return true;
  if (ch >= "0" && ch <= "9") return true;
  if (ch === "_" || ch === "." || ch === "-") return true;
  return upper && ch >= "A" && ch <= "Z";
}

function validKeyChar(ch: string): boolean {
  return isNameChar(ch, false);
}

function validSectionChar(ch: string): boolean {
  return isNameChar(ch, true);
}

function trimSpaceTab(text: string): string {
  let start = 0;
  let end = text.length;
  while (start < end && (text[start] === " " || text[start] === "\t")) start += 1;
  while (end > start && (text[end - 1] === " " || text[end - 1] === "\t")) end -= 1;
  return text.slice(start, end);
}

function parseQuoted(raw: string, line: number): string {
  let out = "";
  let i = 1;
  while (i < raw.length) {
    const ch = raw[i];
    if (ch === "\\") {
      if (i + 1 >= raw.length) {
        throw new Error(`unclosed quote: ${line}`);
      }
      const esc = raw[i + 1];
      if (esc === "\\") out += "\\";
      else if (esc === "\"") out += "\"";
      else if (esc === "n") out += "\n";
      else if (esc === "t") out += "\t";
      else throw new Error(`invalid escape: ${line}`);
      i += 2;
      continue;
    }
    if (ch === "\"") {
      if (i !== raw.length - 1) {
        throw new Error(`invalid line: ${line}`);
      }
      return out;
    }
    out += ch;
    i += 1;
  }
  throw new Error(`unclosed quote: ${line}`);
}

function parseIni(text: string): IniData {
  const sections: string[] = [];
  const entries: IniEntry[] = [];
  const lines = text.split("\n");
  let currentSection: string | null = null;
  for (let index = 0; index < lines.length; index += 1) {
    const lineNumber = index + 1;
    let line = lines[index];
    if (line.endsWith("\r")) {
      line = line.slice(0, -1);
    }
    const trimmed = trimSpaceTab(line);
    if (trimmed === "") continue;
    if (trimmed.startsWith(";") || trimmed.startsWith("#")) continue;
    if (trimmed.startsWith("[")) {
      if (!trimmed.endsWith("]") || trimmed.length < 3) {
        throw new Error(`invalid section: ${lineNumber}`);
      }
      const name = trimmed.slice(1, -1);
      if (name.length === 0) {
        throw new Error(`invalid section: ${lineNumber}`);
      }
      for (let i = 0; i < name.length; i += 1) {
        if (!validSectionChar(name[i])) {
          throw new Error(`invalid section: ${lineNumber}`);
        }
      }
      currentSection = name;
      if (!sections.includes(name)) {
        sections.push(name);
      }
      continue;
    }
    const eq = line.indexOf("=");
    if (eq < 0) {
      throw new Error(`invalid line: ${lineNumber}`);
    }
    const key = trimSpaceTab(line.slice(0, eq)).toLowerCase();
    if (key.length === 0) {
      throw new Error(`invalid line: ${lineNumber}`);
    }
    for (let i = 0; i < key.length; i += 1) {
      if (!validKeyChar(key[i])) {
        throw new Error(`invalid line: ${lineNumber}`);
      }
    }
    if (currentSection === null) {
      throw new Error(`key outside section: ${lineNumber}`);
    }
    for (const entry of entries) {
      if (entry.section === currentSection && entry.key === key) {
        throw new Error(`duplicate key: ${currentSection}.${key}`);
      }
    }
    const raw = trimSpaceTab(line.slice(eq + 1));
    const value = raw.startsWith("\"") ? parseQuoted(raw, lineNumber) : raw;
    entries.push({ section: currentSection, key, value });
  }
  return { sections, entries };
}

function formatValue(value: string): string {
  let quote = value.length === 0;
  if (!quote) {
    const first = value[0];
    const last = value[value.length - 1];
    if (first === " " || first === "\t" || last === " " || last === "\t") {
      quote = true;
    }
  }
  if (!quote) {
    for (let i = 0; i < value.length; i += 1) {
      const ch = value[i];
      if (ch === ";" || ch === "#" || ch === "\"" || ch === "\\" || ch === "\n" || ch === "\t") {
        quote = true;
        break;
      }
    }
  }
  if (!quote) {
    return value;
  }
  let out = "\"";
  for (let i = 0; i < value.length; i += 1) {
    const ch = value[i];
    if (ch === "\\") out += "\\\\";
    else if (ch === "\"") out += "\\\"";
    else if (ch === "\n") out += "\\n";
    else if (ch === "\t") out += "\\t";
    else out += ch;
  }
  return out + "\"";
}

export function mergeIni(base: string, overlay: string): string {
  const merged = parseIni(base);
  const extra = parseIni(overlay);
  for (const section of extra.sections) {
    if (!merged.sections.includes(section)) {
      merged.sections.push(section);
    }
  }
  for (const entry of extra.entries) {
    let found = false;
    for (const existing of merged.entries) {
      if (existing.section === entry.section && existing.key === entry.key) {
        existing.value = entry.value;
        found = true;
        break;
      }
    }
    if (!found) {
      merged.entries.push({ section: entry.section, key: entry.key, value: entry.value });
    }
  }
  const sortedSections = [...merged.sections].sort();
  let out = "";
  for (const section of sortedSections) {
    out += `[${section}]\n`;
    const keys: string[] = [];
    for (const entry of merged.entries) {
      if (entry.section === section && !keys.includes(entry.key)) {
        keys.push(entry.key);
      }
    }
    keys.sort();
    for (const key of keys) {
      const entry = merged.entries.find((e) => e.section === section && e.key === key);
      if (entry) {
        out += `${key}=${formatValue(entry.value)}\n`;
      }
    }
  }
  return out;
}
