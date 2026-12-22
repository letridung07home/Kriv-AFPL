export function shiftText(text: string, shift: number): string {
  const lower = "abcdefghijklmnopqrstuvwxyz";
  const upper = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
  const normalized = ((shift % 26) + 26) % 26;
  let out = "";
  for (const ch of text) {
    const li = lower.indexOf(ch);
    if (li >= 0) {
      out += lower[(li + normalized) % 26];
      continue;
    }
    const ui = upper.indexOf(ch);
    if (ui >= 0) {
      out += upper[(ui + normalized) % 26];
      continue;
    }
    out += ch;
  }
  return out;
}
