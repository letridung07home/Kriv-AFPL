function isAsciiDigit(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

export function luhnCheck(number: string): boolean {
  const digits: number[] = [];
  for (const ch of number) {
    if (ch === " " || ch === "-") {
      continue;
    }
    if (!isAsciiDigit(ch)) {
      return false;
    }
    digits.push(ch.charCodeAt(0) - 48);
  }
  if (digits.length < 2) {
    return false;
  }
  let sum = 0;
  for (let k = 0; k < digits.length; k += 1) {
    let value = digits[digits.length - 1 - k];
    if (k % 2 === 1) {
      value *= 2;
      if (value > 9) {
        value -= 9;
      }
    }
    sum += value;
  }
  return sum % 10 === 0;
}
