type Token =
  | { kind: "num"; value: number }
  | { kind: "op"; op: "+" | "-" | "*" | "/" }
  | { kind: "lparen" }
  | { kind: "rparen" };

type ExprNode =
  | { kind: "num"; value: number }
  | { kind: "neg"; inner: ExprNode }
  | { kind: "bin"; op: "+" | "-" | "*" | "/"; left: ExprNode; right: ExprNode };

type Rat = { num: number; den: number };

function isDigit(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

function tokenize(input: string): Token[] | null {
  const tokens: Token[] = [];
  let i = 0;
  while (i < input.length) {
    const ch = input[i];
    if (ch === " " || ch === "\t") {
      i += 1;
      continue;
    }
    if (isDigit(ch)) {
      let j = i;
      while (j < input.length && isDigit(input[j])) j += 1;
      const value = Number(input.slice(i, j));
      if (!Number.isSafeInteger(value)) return null;
      tokens.push({ kind: "num", value });
      i = j;
      continue;
    }
    if (ch === "+" || ch === "-" || ch === "*" || ch === "/") {
      tokens.push({ kind: "op", op: ch });
      i += 1;
      continue;
    }
    if (ch === "(") {
      tokens.push({ kind: "lparen" });
      i += 1;
      continue;
    }
    if (ch === ")") {
      tokens.push({ kind: "rparen" });
      i += 1;
      continue;
    }
    return null;
  }
  return tokens;
}

class Parser {
  tokens: Token[];
  pos: number;

  constructor(tokens: Token[]) {
    this.tokens = tokens;
    this.pos = 0;
  }

  peek(): Token | undefined {
    return this.tokens[this.pos];
  }

  parseExpr(): ExprNode | null {
    let left = this.parseTerm();
    if (!left) return null;
    while (true) {
      const token = this.peek();
      if (token && token.kind === "op" && (token.op === "+" || token.op === "-")) {
        this.pos += 1;
        const right = this.parseTerm();
        if (!right) return null;
        left = { kind: "bin", op: token.op, left, right };
      } else {
        break;
      }
    }
    return left;
  }

  parseTerm(): ExprNode | null {
    let left = this.parseUnary();
    if (!left) return null;
    while (true) {
      const token = this.peek();
      if (token && token.kind === "op" && (token.op === "*" || token.op === "/")) {
        this.pos += 1;
        const right = this.parseUnary();
        if (!right) return null;
        left = { kind: "bin", op: token.op, left, right };
      } else {
        break;
      }
    }
    return left;
  }

  parseUnary(): ExprNode | null {
    const token = this.peek();
    if (!token) return null;
    if (token.kind === "op" && token.op === "-") {
      this.pos += 1;
      const inner = this.parseUnary();
      if (!inner) return null;
      return { kind: "neg", inner };
    }
    return this.parsePrimary();
  }

  parsePrimary(): ExprNode | null {
    const token = this.peek();
    if (!token) return null;
    if (token.kind === "num") {
      this.pos += 1;
      return { kind: "num", value: token.value };
    }
    if (token.kind === "lparen") {
      this.pos += 1;
      const inner = this.parseExpr();
      if (!inner) return null;
      const closing = this.peek();
      if (!closing || closing.kind !== "rparen") return null;
      this.pos += 1;
      return inner;
    }
    return null;
  }
}

function gcd(a: number, b: number): number {
  let x = Math.abs(a);
  let y = Math.abs(b);
  while (y !== 0) {
    const r = x % y;
    x = y;
    y = r;
  }
  return x;
}

function makeRat(num: number, den: number): Rat {
  if (den === 0) throw new Error("division by zero");
  let n = num;
  let d = den;
  if (d < 0) {
    n = -n;
    d = -d;
  }
  if (n === 0) return { num: 0, den: 1 };
  const g = gcd(n, d);
  return { num: n / g, den: d / g };
}

function evalNode(node: ExprNode): Rat {
  if (node.kind === "num") return { num: node.value, den: 1 };
  if (node.kind === "neg") {
    const inner = evalNode(node.inner);
    return { num: -inner.num, den: inner.den };
  }
  const left = evalNode(node.left);
  const right = evalNode(node.right);
  if (node.op === "+") {
    return makeRat(left.num * right.den + right.num * left.den, left.den * right.den);
  }
  if (node.op === "-") {
    return makeRat(left.num * right.den - right.num * left.den, left.den * right.den);
  }
  if (node.op === "*") {
    return makeRat(left.num * right.num, left.den * right.den);
  }
  if (right.num === 0) throw new Error("division by zero");
  return makeRat(left.num * right.den, left.den * right.num);
}

export function evaluateRational(expression: string): string {
  const tokens = tokenize(expression);
  if (!tokens || tokens.length === 0) throw new Error("invalid expression");
  const parser = new Parser(tokens);
  const tree = parser.parseExpr();
  if (!tree || parser.pos !== tokens.length) throw new Error("invalid expression");
  const result = evalNode(tree);
  if (result.den === 1) return String(result.num);
  return `${result.num}/${result.den}`;
}
