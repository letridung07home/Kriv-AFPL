export type EvalResult =
  | { ok: true; value: number }
  | { ok: false; error: string };

type Token =
  | { kind: "num"; value: number }
  | { kind: "op"; op: "+" | "-" | "*" | "/" }
  | { kind: "lparen" }
  | { kind: "rparen" };

type ExprNode =
  | { kind: "num"; value: number }
  | { kind: "bin"; op: "+" | "-" | "*" | "/"; left: ExprNode; right: ExprNode };

function tokenize(input: string): Token[] | null {
  const tokens: Token[] = [];
  let i = 0;
  while (i < input.length) {
    const ch = input[i];
    if (ch === " " || ch === "\t" || ch === "\n" || ch === "\r") {
      i += 1;
      continue;
    }
    if (ch >= "0" && ch <= "9") {
      let j = i;
      while (j < input.length && input[j] >= "0" && input[j] <= "9") j += 1;
      tokens.push({ kind: "num", value: Number(input.slice(i, j)) });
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
    let left = this.parseFactor();
    if (!left) return null;
    while (true) {
      const token = this.peek();
      if (token && token.kind === "op" && (token.op === "*" || token.op === "/")) {
        this.pos += 1;
        const right = this.parseFactor();
        if (!right) return null;
        left = { kind: "bin", op: token.op, left, right };
      } else {
        break;
      }
    }
    return left;
  }

  parseFactor(): ExprNode | null {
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

function evaluate(node: ExprNode): { value: number; divZero: boolean } {
  if (node.kind === "num") return { value: node.value, divZero: false };
  const left = evaluate(node.left);
  const right = evaluate(node.right);
  const divZero = left.divZero || right.divZero;
  if (node.op === "+") return { value: left.value + right.value, divZero };
  if (node.op === "-") return { value: left.value - right.value, divZero };
  if (node.op === "*") return { value: left.value * right.value, divZero };
  if (right.value === 0) return { value: 0, divZero: true };
  return { value: Math.trunc(left.value / right.value), divZero };
}

export function evalExpr(input: string): EvalResult {
  const tokens = tokenize(input);
  if (!tokens || tokens.length === 0) return { ok: false, error: "syntax" };
  const parser = new Parser(tokens);
  const tree = parser.parseExpr();
  if (!tree || parser.pos !== tokens.length) return { ok: false, error: "syntax" };
  const result = evaluate(tree);
  if (result.divZero) return { ok: false, error: "division by zero" };
  return { ok: true, value: result.value };
}
