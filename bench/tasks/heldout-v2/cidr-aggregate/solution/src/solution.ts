interface Range {
  start: number;
  end: number;
}

function parseNumber(text: string, maxValue: number): number {
  if (text.length === 0) throw new Error("invalid cidr");
  if (text.length > 1 && text[0] === "0") throw new Error("invalid cidr");
  let value = 0;
  for (const ch of text) {
    if (ch < "0" || ch > "9") throw new Error("invalid cidr");
    value = value * 10 + (ch.charCodeAt(0) - 48);
    if (value > maxValue) throw new Error("invalid cidr");
  }
  return value;
}

function parseAddress(text: string): number {
  const parts = text.split(".");
  if (parts.length !== 4) throw new Error("invalid cidr");
  let value = 0;
  for (const part of parts) {
    value = value * 256 + parseNumber(part, 255);
  }
  return value;
}

function parseCidr(text: string): Range {
  const parts = text.split("/");
  if (parts.length !== 2) throw new Error("invalid cidr");
  const value = parseAddress(parts[0]);
  const prefix = parseNumber(parts[1], 32);
  const size = 2 ** (32 - prefix);
  const start = Math.floor(value / size) * size;
  return { start, end: start + size - 1 };
}

function formatAddress(value: number): string {
  const a = Math.floor(value / 16777216);
  const r1 = value % 16777216;
  const b = Math.floor(r1 / 65536);
  const r2 = r1 % 65536;
  const c = Math.floor(r2 / 256);
  const d = r2 % 256;
  return `${a}.${b}.${c}.${d}`;
}

function splitRange(start: number, end: number): string[] {
  const out: string[] = [];
  let current = start;
  while (current <= end) {
    let chosen = 32;
    for (let prefix = 0; prefix <= 32; prefix += 1) {
      const size = 2 ** (32 - prefix);
      if (current % size === 0 && current + size - 1 <= end) {
        chosen = prefix;
        break;
      }
    }
    const size = 2 ** (32 - chosen);
    out.push(`${formatAddress(current)}/${chosen}`);
    current += size;
  }
  return out;
}

export function aggregateCidrs(cidrs: string[]): string[] {
  const ranges = cidrs.map(parseCidr);
  ranges.sort((a, b) => (a.start !== b.start ? a.start - b.start : a.end - b.end));
  const merged: Range[] = [];
  for (const range of ranges) {
    const last = merged[merged.length - 1];
    if (last !== undefined && range.start <= last.end + 1) {
      if (range.end > last.end) last.end = range.end;
    } else {
      merged.push({ start: range.start, end: range.end });
    }
  }
  const out: string[] = [];
  for (const range of merged) {
    out.push(...splitRange(range.start, range.end));
  }
  return out;
}
