function isAllowed(ch: string): boolean {
  return (ch >= "a" && ch <= "z") || (ch >= "A" && ch <= "Z") || ch === " ";
}

export function rleEncode(text: string): string {
  let out = "";
  let i = 0;
  while (i < text.length) {
    const ch = text[i];
    if (!isAllowed(ch)) throw new Error("invalid input");
    let j = i + 1;
    while (j < text.length && text[j] === ch) j += 1;
    out += ch + String(j - i);
    i = j;
  }
  return out;
}

export function rleDecode(encoded: string): string {
  let out = "";
  let i = 0;
  while (i < encoded.length) {
    const ch = encoded[i];
    if (!isAllowed(ch)) throw new Error("invalid input");
    i += 1;
    const start = i;
    while (i < encoded.length && encoded[i] >= "0" && encoded[i] <= "9") i += 1;
    if (i === start) throw new Error("invalid input");
    const digits = encoded.slice(start, i);
    if (digits[0] === "0") throw new Error("invalid input");
    const count = Number(digits);
    if (!Number.isSafeInteger(count) || count < 1) throw new Error("invalid input");
    out += ch.repeat(count);
  }
  return out;
}
