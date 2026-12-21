export type RunResult =
  | { ok: true; output: string[]; vars: Record<string, number> }
  | { ok: false; error: string; line: number; output: string[]; vars: Record<string, number> };

interface Token {
  kind: "num" | "name" | "op" | "lparen" | "rparen";
  text: string;
  value: number;
}

type Expr =
  | { kind: "num"; value: number }
  | { kind: "name"; name: string }
  | { kind: "neg"; operand: Expr }
  | { kind: "bin"; op: "+" | "-" | "*" | "/"; left: Expr; right: Expr };

type EvalOutcome = { ok: true; value: number } | { ok: false; error: string };

type ParseStep = { expr: Expr; next: number };

function tokenize(text: string): Token[] | null {
  const tokens: Token[] = [];
  let i = 0;
  while (i < text.length) {
    const ch = text[i];
    if (/\s/.test(ch)) {
      i += 1;
      continue;
    }
    if (ch >= "0" && ch <= "9") {
      let j = i;
      while (j < text.length && text[j] >= "0" && text[j] <= "9") j += 1;
      const raw = text.slice(i, j);
      tokens.push({ kind: "num", text: raw, value: Number(raw) });
      i = j;
      continue;
    }
    if (/[A-Za-z_]/.test(ch)) {
      let j = i;
      while (j < text.length && /[A-Za-z0-9_]/.test(text[j])) j += 1;
      const raw = text.slice(i, j);
      if (raw === "let" || raw === "print") return null;
      tokens.push({ kind: "name", text: raw, value: 0 });
      i = j;
      continue;
    }
    if (ch === "(" || ch === ")" || ch === "+" || ch === "-" || ch === "*" || ch === "/") {
      const kind = ch === "(" ? "lparen" : ch === ")" ? "rparen" : "op";
      tokens.push({ kind, text: ch, value: 0 });
      i += 1;
      continue;
    }
    return null;
  }
  return tokens;
}

function parsePrimary(tokens: Token[], pos: number): ParseStep | null {
  if (pos >= tokens.length) return null;
  const token = tokens[pos];
  if (token.kind === "num") return { expr: { kind: "num", value: token.value }, next: pos + 1 };
  if (token.kind === "name") return { expr: { kind: "name", name: token.text }, next: pos + 1 };
  if (token.kind === "lparen") {
    const inner = parseAdd(tokens, pos + 1);
    if (!inner) return null;
    if (inner.next >= tokens.length || tokens[inner.next].kind !== "rparen") return null;
    return { expr: inner.expr, next: inner.next + 1 };
  }
  return null;
}

function parseUnary(tokens: Token[], pos: number): ParseStep | null {
  if (pos < tokens.length && tokens[pos].kind === "op" && tokens[pos].text === "-") {
    const operand = parseUnary(tokens, pos + 1);
    if (!operand) return null;
    return { expr: { kind: "neg", operand: operand.expr }, next: operand.next };
  }
  return parsePrimary(tokens, pos);
}

function parseMul(tokens: Token[], pos: number): ParseStep | null {
  const first = parseUnary(tokens, pos);
  if (!first) return null;
  let expr: Expr = first.expr;
  let next = first.next;
  while (
    next < tokens.length &&
    tokens[next].kind === "op" &&
    (tokens[next].text === "*" || tokens[next].text === "/")
  ) {
    const op: "*" | "/" = tokens[next].text === "*" ? "*" : "/";
    const right = parseUnary(tokens, next + 1);
    if (!right) return null;
    expr = { kind: "bin", op, left: expr, right: right.expr };
    next = right.next;
  }
  return { expr, next };
}

function parseAdd(tokens: Token[], pos: number): ParseStep | null {
  const first = parseMul(tokens, pos);
  if (!first) return null;
  let expr: Expr = first.expr;
  let next = first.next;
  while (
    next < tokens.length &&
    tokens[next].kind === "op" &&
    (tokens[next].text === "+" || tokens[next].text === "-")
  ) {
    const op: "+" | "-" = tokens[next].text === "+" ? "+" : "-";
    const right = parseMul(tokens, next + 1);
    if (!right) return null;
    expr = { kind: "bin", op, left: expr, right: right.expr };
    next = right.next;
  }
  return { expr, next };
}

function parseExpression(text: string): Expr | null {
  const tokens = tokenize(text);
  if (!tokens || tokens.length === 0) return null;
  const parsed = parseAdd(tokens, 0);
  if (!parsed || parsed.next !== tokens.length) return null;
  return parsed.expr;
}

function evaluate(expr: Expr, vars: Map<string, number>): EvalOutcome {
  if (expr.kind === "num") return { ok: true, value: expr.value };
  if (expr.kind === "name") {
    const value = vars.get(expr.name);
    if (value === undefined) return { ok: false, error: "unknown variable" };
    return { ok: true, value };
  }
  if (expr.kind === "neg") {
    const inner = evaluate(expr.operand, vars);
    if (!inner.ok) return inner;
    return { ok: true, value: inner.value === 0 ? 0 : -inner.value };
  }
  const left = evaluate(expr.left, vars);
  if (!left.ok) return left;
  const right = evaluate(expr.right, vars);
  if (!right.ok) return right;
  if (expr.op === "+") return { ok: true, value: left.value + right.value };
  if (expr.op === "-") return { ok: true, value: left.value - right.value };
  if (expr.op === "*") return { ok: true, value: left.value * right.value };
  if (right.value === 0) return { ok: false, error: "division by zero" };
  return { ok: true, value: Math.trunc(left.value / right.value) };
}

export function runProgram(source: string): RunResult {
  const vars = new Map<string, number>();
  const output: string[] = [];
  const lines = source.split(/\r?\n/);
  const snapshotVars = (): Record<string, number> => Object.fromEntries(vars);
  const fail = (error: string, line: number): RunResult => ({
    ok: false,
    error,
    line,
    output: [...output],
    vars: snapshotVars(),
  });

  for (let index = 0; index < lines.length; index += 1) {
    const lineNumber = index + 1;
    const raw = lines[index];
    const hashIndex = raw.indexOf("#");
    const text = (hashIndex >= 0 ? raw.slice(0, hashIndex) : raw).trim();
    if (text.length === 0) continue;

    if (text.startsWith("let ")) {
      const rest = text.slice(4).trimStart();
      const nameMatch = /^[A-Za-z_][A-Za-z0-9_]*/.exec(rest);
      if (!nameMatch) return fail("syntax", lineNumber);
      const name = nameMatch[0];
      if (name === "let" || name === "print") return fail("syntax", lineNumber);
      const afterName = rest.slice(name.length).trimStart();
      if (afterName.length === 0 || afterName[0] !== "=") return fail("syntax", lineNumber);
      const expr = parseExpression(afterName.slice(1).trim());
      if (!expr) return fail("syntax", lineNumber);
      if (vars.has(name)) return fail("duplicate variable", lineNumber);
      const result = evaluate(expr, vars);
      if (!result.ok) return fail(result.error, lineNumber);
      vars.set(name, result.value);
      continue;
    }

    if (text.startsWith("print ")) {
      const expr = parseExpression(text.slice(6).trim());
      if (!expr) return fail("syntax", lineNumber);
      const result = evaluate(expr, vars);
      if (!result.ok) return fail(result.error, lineNumber);
      output.push(String(result.value));
      continue;
    }

    const nameMatch = /^[A-Za-z_][A-Za-z0-9_]*/.exec(text);
    if (!nameMatch) return fail("syntax", lineNumber);
    const name = nameMatch[0];
    if (name === "let" || name === "print") return fail("syntax", lineNumber);
    const afterName = text.slice(name.length).trimStart();
    if (afterName.length === 0 || afterName[0] !== "=") return fail("syntax", lineNumber);
    const expr = parseExpression(afterName.slice(1).trim());
    if (!expr) return fail("syntax", lineNumber);
    if (!vars.has(name)) return fail("unknown variable", lineNumber);
    const result = evaluate(expr, vars);
    if (!result.ok) return fail(result.error, lineNumber);
    vars.set(name, result.value);
  }

  return { ok: true, output, vars: snapshotVars() };
}
