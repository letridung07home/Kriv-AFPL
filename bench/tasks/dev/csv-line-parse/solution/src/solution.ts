export function parseCsvLine(line: string): string[] {
  const fields: string[] = [];
  let i = 0;
  const n = line.length;
  while (true) {
    if (i < n && line[i] === '"') {
      i += 1;
      let value = "";
      let closed = false;
      while (i < n) {
        const ch = line[i];
        if (ch === '"') {
          if (i + 1 < n && line[i + 1] === '"') {
            value += '"';
            i += 2;
          } else {
            i += 1;
            closed = true;
            break;
          }
        } else {
          value += ch;
          i += 1;
        }
      }
      if (!closed) {
        throw new Error("unterminated quoted field");
      }
      if (i < n && line[i] !== ",") {
        throw new Error("unexpected character after closing quote");
      }
      fields.push(value);
    } else {
      let value = "";
      while (i < n && line[i] !== ",") {
        value += line[i];
        i += 1;
      }
      fields.push(value);
    }
    if (i < n && line[i] === ",") {
      i += 1;
      continue;
    }
    break;
  }
  return fields;
}
