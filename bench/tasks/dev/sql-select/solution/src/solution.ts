export type Row = { [key: string]: string | number | null };

interface Token {
  kind: "ident" | "number" | "string" | "op" | "punct";
  text: string;
}

interface Condition {
  column: string;
  op: string;
  literal: string | number;
}

interface OrderKey {
  column: string;
  desc: boolean;
}

interface ParsedQuery {
  wildcard: boolean;
  columns: string[];
  conditions: Condition[];
  order: OrderKey[];
  limit: number | undefined;
  offset: number;
}

const KEYWORDS = new Set([
  "SELECT",
  "FROM",
  "WHERE",
  "AND",
  "ORDER",
  "BY",
  "ASC",
  "DESC",
  "LIMIT",
  "OFFSET",
]);

function invalid(): never {
  throw new Error("invalid query");
}

function isDigit(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

function isIdentStart(ch: string): boolean {
  return (ch >= "a" && ch <= "z") || (ch >= "A" && ch <= "Z") || ch === "_";
}

function isIdentPart(ch: string): boolean {
  return isIdentStart(ch) || isDigit(ch);
}

function tokenize(sql: string): Token[] {
  const tokens: Token[] = [];
  let i = 0;
  while (i < sql.length) {
    const ch = sql[i];
    if (ch === " " || ch === "\t" || ch === "\n" || ch === "\r") {
      i += 1;
      continue;
    }
    if (isIdentStart(ch)) {
      let j = i + 1;
      while (j < sql.length && isIdentPart(sql[j])) j += 1;
      tokens.push({ kind: "ident", text: sql.slice(i, j) });
      i = j;
      continue;
    }
    if (isDigit(ch)) {
      let j = i + 1;
      while (j < sql.length && isDigit(sql[j])) j += 1;
      tokens.push({ kind: "number", text: sql.slice(i, j) });
      i = j;
      continue;
    }
    if (ch === "-" && i + 1 < sql.length && isDigit(sql[i + 1])) {
      let j = i + 2;
      while (j < sql.length && isDigit(sql[j])) j += 1;
      tokens.push({ kind: "number", text: sql.slice(i, j) });
      i = j;
      continue;
    }
    if (ch === "'") {
      let j = i + 1;
      while (j < sql.length && sql[j] !== "'") j += 1;
      if (j >= sql.length) invalid();
      tokens.push({ kind: "string", text: sql.slice(i + 1, j) });
      i = j + 1;
      continue;
    }
    const two = sql.slice(i, i + 2);
    if (two === "!=" || two === "<=" || two === ">=") {
      tokens.push({ kind: "op", text: two });
      i += 2;
      continue;
    }
    if (ch === "=" || ch === "<" || ch === ">") {
      tokens.push({ kind: "op", text: ch });
      i += 1;
      continue;
    }
    if (ch === "," || ch === "*") {
      tokens.push({ kind: "punct", text: ch });
      i += 1;
      continue;
    }
    invalid();
  }
  return tokens;
}

function parseQuery(sql: string): ParsedQuery {
  const tokens = tokenize(sql);
  let pos = 0;

  const peek = (): Token | undefined => tokens[pos];
  const next = (): Token | undefined => {
    const tok = tokens[pos];
    pos += 1;
    return tok;
  };
  const isWord = (tok: Token | undefined, word: string): boolean =>
    tok !== undefined && tok.kind === "ident" && tok.text.toUpperCase() === word;
  const expectWord = (word: string): void => {
    const tok = next();
    if (!isWord(tok, word)) invalid();
  };
  const parseColumn = (): string => {
    const tok = next();
    if (!tok || tok.kind !== "ident") invalid();
    if (KEYWORDS.has(tok.text.toUpperCase())) invalid();
    return tok.text;
  };
  const isPunct = (tok: Token | undefined, text: string): boolean =>
    tok !== undefined && tok.kind === "punct" && tok.text === text;

  expectWord("SELECT");

  let wildcard = false;
  const columns: string[] = [];
  if (isPunct(peek(), "*")) {
    next();
    wildcard = true;
  } else {
    columns.push(parseColumn());
    while (isPunct(peek(), ",")) {
      next();
      columns.push(parseColumn());
    }
  }

  expectWord("FROM");
  const table = next();
  if (!table || table.kind !== "ident" || table.text !== "t") invalid();

  const conditions: Condition[] = [];
  if (isWord(peek(), "WHERE")) {
    next();
    for (;;) {
      const column = parseColumn();
      const opTok = next();
      if (!opTok || opTok.kind !== "op") invalid();
      const op = opTok.text;
      if (op !== "=" && op !== "!=" && op !== "<" && op !== "<=" && op !== ">" && op !== ">=") {
        invalid();
      }
      const litTok = next();
      if (!litTok) invalid();
      let literal: string | number;
      if (litTok.kind === "string") {
        literal = litTok.text;
      } else if (litTok.kind === "number") {
        const n = Number(litTok.text);
        if (!Number.isFinite(n)) invalid();
        literal = n;
      } else {
        invalid();
      }
      conditions.push({ column, op, literal });
      if (isWord(peek(), "AND")) {
        next();
        continue;
      }
      break;
    }
  }

  const order: OrderKey[] = [];
  if (isWord(peek(), "ORDER")) {
    next();
    expectWord("BY");
    for (;;) {
      const column = parseColumn();
      let desc = false;
      if (isWord(peek(), "ASC")) {
        next();
      } else if (isWord(peek(), "DESC")) {
        next();
        desc = true;
      }
      order.push({ column, desc });
      if (isPunct(peek(), ",")) {
        next();
        continue;
      }
      break;
    }
  }

  let limit: number | undefined = undefined;
  let offset = 0;
  if (isWord(peek(), "LIMIT")) {
    next();
    const nTok = next();
    if (!nTok || nTok.kind !== "number" || !/^[0-9]+$/.test(nTok.text)) invalid();
    const n = Number(nTok.text);
    if (!Number.isSafeInteger(n)) invalid();
    limit = n;
    if (isWord(peek(), "OFFSET")) {
      next();
      const mTok = next();
      if (!mTok || mTok.kind !== "number" || !/^[0-9]+$/.test(mTok.text)) invalid();
      const m = Number(mTok.text);
      if (!Number.isSafeInteger(m)) invalid();
      offset = m;
    }
  }

  if (pos !== tokens.length) invalid();

  return { wildcard, columns, conditions, order, limit, offset };
}

function getValue(row: Row, column: string): string | number | null {
  if (!Object.prototype.hasOwnProperty.call(row, column)) return null;
  const value = row[column];
  return value === undefined ? null : value;
}

function matchesCondition(row: Row, cond: Condition): boolean {
  const value = getValue(row, cond.column);
  const literal = cond.literal;
  if (value === null) return false;
  if (cond.op === "=") return value === literal;
  if (cond.op === "!=") return value !== literal;
  let cmp: number;
  if (typeof value === "number" && typeof literal === "number") {
    cmp = value < literal ? -1 : value > literal ? 1 : 0;
  } else if (typeof value === "string" && typeof literal === "string") {
    cmp = value < literal ? -1 : value > literal ? 1 : 0;
  } else {
    return false;
  }
  if (cond.op === "<") return cmp < 0;
  if (cond.op === "<=") return cmp <= 0;
  if (cond.op === ">") return cmp > 0;
  if (cond.op === ">=") return cmp >= 0;
  return false;
}

function compareValues(
  a: string | number | null,
  b: string | number | null,
): number {
  if (a === null && b === null) return 0;
  if (a === null) return -1;
  if (b === null) return 1;
  if (typeof a === "number" && typeof b === "number") {
    return a < b ? -1 : a > b ? 1 : 0;
  }
  if (typeof a === "string" && typeof b === "string") {
    return a < b ? -1 : a > b ? 1 : 0;
  }
  return typeof a === "number" ? -1 : 1;
}

export function query(rows: Row[], sql: string): Row[] {
  const parsed = parseQuery(sql);

  const selected: string[] = [];
  const selectedSeen = new Set<string>();
  if (parsed.wildcard) {
    for (const row of rows) {
      for (const key of Object.keys(row)) {
        if (!selectedSeen.has(key)) {
          selectedSeen.add(key);
          selected.push(key);
        }
      }
    }
  } else {
    for (const column of parsed.columns) {
      if (!selectedSeen.has(column)) {
        selectedSeen.add(column);
        selected.push(column);
      }
    }
  }

  const filtered: { row: Row; index: number }[] = [];
  rows.forEach((row, index) => {
    if (parsed.conditions.every((cond) => matchesCondition(row, cond))) {
      filtered.push({ row, index });
    }
  });

  if (parsed.order.length > 0) {
    const keys = parsed.order;
    filtered.sort((a, b) => {
      for (const key of keys) {
        const cmp = compareValues(getValue(a.row, key.column), getValue(b.row, key.column));
        if (cmp !== 0) return key.desc ? -cmp : cmp;
      }
      return a.index - b.index;
    });
  }

  const start = parsed.offset;
  const end = parsed.limit === undefined ? undefined : start + parsed.limit;
  const sliced = filtered.slice(start, end);

  return sliced.map(({ row }) => {
    const out: Row = {};
    for (const column of selected) {
      out[column] = getValue(row, column);
    }
    return out;
  });
}
