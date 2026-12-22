export function wrapText(text: string, width: number): string[] {
  if (!Number.isInteger(width) || width <= 0) {
    throw new Error("invalid width");
  }
  const words: string[] = [];
  let current = "";
  for (const ch of text) {
    if (ch === " " || ch === "\t" || ch === "\n" || ch === "\r") {
      if (current !== "") {
        words.push(current);
        current = "";
      }
    } else {
      current += ch;
    }
  }
  if (current !== "") {
    words.push(current);
  }
  const lines: string[] = [];
  let line = "";
  for (const word of words) {
    if (line === "") {
      line = word;
    } else if (line.length + 1 + word.length <= width) {
      line += " " + word;
    } else {
      lines.push(line);
      line = word;
    }
  }
  if (line !== "") {
    lines.push(line);
  }
  return lines;
}
