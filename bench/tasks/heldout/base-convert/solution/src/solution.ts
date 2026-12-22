const DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

function digitValue(ch: string): number {
  return DIGITS.indexOf(ch.toUpperCase());
}

export function convertBase(text: string, fromBase: number, toBase: number): string {
  if (
    !Number.isInteger(fromBase) ||
    !Number.isInteger(toBase) ||
    fromBase < 2 ||
    fromBase > 36 ||
    toBase < 2 ||
    toBase > 36
  ) {
    throw new Error("invalid base");
  }
  if (text.length === 0) {
    throw new Error("invalid digits");
  }
  let index = 0;
  let negative = false;
  if (text[0] === "-") {
    negative = true;
    index = 1;
  }
  if (index >= text.length) {
    throw new Error("invalid digits");
  }
  let value = 0;
  for (; index < text.length; index += 1) {
    const ch = text[index];
    const digit = digitValue(ch);
    if (digit < 0 || digit >= fromBase) {
      throw new Error("invalid digits");
    }
    value = value * fromBase + digit;
  }
  if (value === 0) {
    return "0";
  }
  let out = "";
  let rest = value;
  while (rest > 0) {
    const digit = rest % toBase;
    out = DIGITS[digit] + out;
    rest = Math.floor(rest / toBase);
  }
  return (negative ? "-" : "") + out;
}
