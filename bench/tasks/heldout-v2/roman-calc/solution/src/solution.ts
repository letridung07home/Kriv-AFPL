const THOUSANDS = ["", "M", "MM", "MMM"];
const HUNDREDS = ["", "C", "CC", "CCC", "CD", "D", "DC", "DCC", "DCCC", "CM"];
const TENS = ["", "X", "XX", "XXX", "XL", "L", "LX", "LXX", "LXXX", "XC"];
const ONES = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
const ROMAN_DIGITS = "IVXLCDM";

function toRoman(value: number): string {
  const thousands = Math.floor(value / 1000);
  const hundreds = Math.floor((value % 1000) / 100);
  const tens = Math.floor((value % 100) / 10);
  const ones = value % 10;
  return THOUSANDS[thousands] + HUNDREDS[hundreds] + TENS[tens] + ONES[ones];
}

function digitValue(ch: string): number {
  if (ch === "I") return 1;
  if (ch === "V") return 5;
  if (ch === "X") return 10;
  if (ch === "L") return 50;
  if (ch === "C") return 100;
  if (ch === "D") return 500;
  return 1000;
}

function fromRoman(token: string): number {
  if (token === "N") {
    return 0;
  }
  if (token.length === 0) {
    throw new Error("invalid numeral");
  }
  for (let i = 0; i < token.length; i += 1) {
    if (!ROMAN_DIGITS.includes(token[i])) {
      throw new Error("invalid numeral");
    }
  }
  let total = 0;
  for (let i = 0; i < token.length; i += 1) {
    const current = digitValue(token[i]);
    const next = i + 1 < token.length ? digitValue(token[i + 1]) : 0;
    if (current < next) {
      total -= current;
    } else {
      total += current;
    }
  }
  if (total < 1 || total > 3999 || toRoman(total) !== token) {
    throw new Error("invalid numeral");
  }
  return total;
}

function tokenize(expression: string): string[] {
  const tokens: string[] = [];
  let i = 0;
  while (i < expression.length) {
    const ch = expression[i];
    if (ch === " " || ch === "\t") {
      i += 1;
      continue;
    }
    if ("+-*/".includes(ch)) {
      tokens.push(ch);
      i += 1;
      continue;
    }
    let j = i;
    while (j < expression.length) {
      const c = expression[j];
      if (c === " " || c === "\t" || "+-*/".includes(c)) {
        break;
      }
      j += 1;
    }
    tokens.push(expression.slice(i, j));
    i = j;
  }
  return tokens;
}

function isOperator(token: string): boolean {
  return token.length === 1 && "+-*/".includes(token);
}

export function evaluateRoman(expression: string): string {
  const tokens = tokenize(expression);
  if (tokens.length !== 3) {
    throw new Error("invalid expression");
  }
  if (isOperator(tokens[0]) || !isOperator(tokens[1]) || isOperator(tokens[2])) {
    throw new Error("invalid expression");
  }
  const left = fromRoman(tokens[0]);
  const right = fromRoman(tokens[2]);
  const op = tokens[1];
  let result: number;
  if (op === "+") {
    result = left + right;
  } else if (op === "-") {
    result = left - right;
  } else if (op === "*") {
    result = left * right;
  } else {
    if (right === 0) {
      throw new Error("division by zero");
    }
    result = Math.trunc(left / right);
  }
  if (result < 1 || result > 3999) {
    throw new Error("out of range");
  }
  return toRoman(result);
}
