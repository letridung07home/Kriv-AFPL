function hexValue(ch: string): number {
  if (ch >= "0" && ch <= "9") return ch.charCodeAt(0) - 48;
  if (ch >= "a" && ch <= "f") return ch.charCodeAt(0) - 87;
  if (ch >= "A" && ch <= "F") return ch.charCodeAt(0) - 55;
  return -1;
}

function decodeComponent(raw: string): string {
  let out = "";
  for (let i = 0; i < raw.length; i += 1) {
    const ch = raw[i];
    if (ch === "+") {
      out += " ";
      continue;
    }
    if (ch === "%") {
      if (i + 2 >= raw.length) {
        throw new Error("invalid encoding");
      }
      const hi = hexValue(raw[i + 1]);
      const lo = hexValue(raw[i + 2]);
      if (hi < 0 || lo < 0) {
        throw new Error("invalid encoding");
      }
      const code = hi * 16 + lo;
      if (code < 0x20 || code > 0x7e) {
        throw new Error("invalid encoding");
      }
      out += String.fromCharCode(code);
      i += 2;
      continue;
    }
    out += ch;
  }
  return out;
}

export function parseQuery(query: string): Record<string, string> {
  const text = query.startsWith("?") ? query.slice(1) : query;
  const out: Record<string, string> = {};
  if (text === "") {
    return out;
  }
  for (const segment of text.split("&")) {
    if (segment === "") {
      continue;
    }
    const eq = segment.indexOf("=");
    const rawKey = eq === -1 ? segment : segment.slice(0, eq);
    const rawValue = eq === -1 ? "" : segment.slice(eq + 1);
    out[decodeComponent(rawKey)] = decodeComponent(rawValue);
  }
  return out;
}
