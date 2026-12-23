interface SemVer {
  major: number;
  minor: number;
  patch: number;
  pre: string[];
}

type CmpOp = ">=" | "<=" | ">" | "<" | "=";

interface Constraint {
  op: CmpOp;
  ver: SemVer;
}

interface Pattern {
  kind: 0 | 1 | 2 | 3;
  major: number;
  minor: number;
  patch: number;
  pre: string[];
}

function invalid(message: string): never {
  throw new Error(message);
}

function isDigits(text: string): boolean {
  return /^[0-9]+$/.test(text);
}

function isIdent(text: string): boolean {
  return /^[0-9A-Za-z-]+$/.test(text);
}

function parseNumericPart(text: string, message: string): number {
  if (!/^(0|[1-9][0-9]*)$/.test(text)) invalid(message);
  return Number(text);
}

function parsePrerelease(text: string, message: string): string[] {
  if (text.length === 0) invalid(message);
  const parts = text.split(".");
  for (const part of parts) {
    if (!isIdent(part)) invalid(message);
    if (isDigits(part) && part.length > 1 && part.startsWith("0")) invalid(message);
  }
  return parts;
}

function parseBuild(text: string, message: string): void {
  if (text.length === 0) invalid(message);
  for (const part of text.split(".")) {
    if (!isIdent(part)) invalid(message);
  }
}

function parseVersion(text: string): SemVer {
  const message = "invalid version";
  if (text.length === 0) invalid(message);
  let rest = text;
  const plus = rest.indexOf("+");
  if (plus >= 0) {
    parseBuild(rest.slice(plus + 1), message);
    rest = rest.slice(0, plus);
  }
  let pre: string[] = [];
  const dash = rest.indexOf("-");
  if (dash >= 0) {
    pre = parsePrerelease(rest.slice(dash + 1), message);
    rest = rest.slice(0, dash);
  }
  const parts = rest.split(".");
  if (parts.length !== 3) invalid(message);
  return {
    major: parseNumericPart(parts[0], message),
    minor: parseNumericPart(parts[1], message),
    patch: parseNumericPart(parts[2], message),
    pre,
  };
}

function compareVersions(a: SemVer, b: SemVer): number {
  if (a.major !== b.major) return a.major < b.major ? -1 : 1;
  if (a.minor !== b.minor) return a.minor < b.minor ? -1 : 1;
  if (a.patch !== b.patch) return a.patch < b.patch ? -1 : 1;
  if (a.pre.length === 0 && b.pre.length === 0) return 0;
  if (a.pre.length === 0) return 1;
  if (b.pre.length === 0) return -1;
  const n = Math.min(a.pre.length, b.pre.length);
  for (let i = 0; i < n; i += 1) {
    const x = a.pre[i];
    const y = b.pre[i];
    if (x === y) continue;
    const xn = isDigits(x);
    const yn = isDigits(y);
    if (xn && yn) {
      const xi = Number(x);
      const yi = Number(y);
      return xi < yi ? -1 : 1;
    }
    if (xn) return -1;
    if (yn) return 1;
    return x < y ? -1 : 1;
  }
  if (a.pre.length === b.pre.length) return 0;
  return a.pre.length < b.pre.length ? -1 : 1;
}

function makeVersion(major: number, minor: number, patch: number, pre: string[] = []): SemVer {
  return { major, minor, patch, pre };
}

function parsePattern(text: string, allowWildcard: boolean, message: string): Pattern {
  if (text.length === 0 || text.includes("+")) invalid(message);
  let core = text;
  let pre: string[] = [];
  const dash = core.indexOf("-");
  if (dash >= 0) {
    pre = parsePrerelease(core.slice(dash + 1), message);
    core = core.slice(0, dash);
  }
  const parts = core.split(".");
  if (parts.length < 1 || parts.length > 3) invalid(message);
  const values: number[] = [];
  let sawWildcard = false;
  for (const part of parts) {
    if (part === "*" || part === "x" || part === "X") {
      if (!allowWildcard) invalid(message);
      sawWildcard = true;
      continue;
    }
    if (sawWildcard) invalid(message);
    values.push(parseNumericPart(part, message));
  }
  if (pre.length > 0 && (parts.length !== 3 || sawWildcard)) invalid(message);
  const kind = values.length as 0 | 1 | 2 | 3;
  return {
    kind,
    major: values.length >= 1 ? values[0] : 0,
    minor: values.length >= 2 ? values[1] : 0,
    patch: values.length >= 3 ? values[2] : 0,
    pre,
  };
}

function anyConstraints(): Constraint[] {
  return [{ op: ">=", ver: makeVersion(0, 0, 0) }];
}

function expandComparator(token: string): Constraint[] {
  const message = "invalid range";
  let op = "";
  let rest = token;
  const prefixes = [">=", "<=", "^", "~", ">", "<", "="];
  for (const prefix of prefixes) {
    if (token.startsWith(prefix)) {
      op = prefix;
      rest = token.slice(prefix.length);
      break;
    }
  }
  const p = parsePattern(rest, true, message);
  if (p.kind === 0) {
    if (op === ">" || op === "<") invalid(message);
    return anyConstraints();
  }
  if (p.kind === 3) {
    const v = makeVersion(p.major, p.minor, p.patch, p.pre);
    if (op === ">") return [{ op: ">", ver: v }];
    if (op === ">=") return [{ op: ">=", ver: v }];
    if (op === "<") return [{ op: "<", ver: v }];
    if (op === "<=") return [{ op: "<=", ver: v }];
    if (op === "=" || op === "") return [{ op: "=", ver: v }];
    if (op === "^") {
      let upper: SemVer;
      if (v.major > 0) upper = makeVersion(v.major + 1, 0, 0);
      else if (v.minor > 0) upper = makeVersion(0, v.minor + 1, 0);
      else upper = makeVersion(0, 0, v.patch + 1);
      return [
        { op: ">=", ver: v },
        { op: "<", ver: upper },
      ];
    }
    return [
      { op: ">=", ver: v },
      { op: "<", ver: makeVersion(v.major, v.minor + 1, 0) },
    ];
  }
  if (p.kind === 2) {
    const lower = makeVersion(p.major, p.minor, 0);
    if (op === ">=") return [{ op: ">=", ver: lower }];
    if (op === ">") return [{ op: ">=", ver: makeVersion(p.major, p.minor + 1, 0) }];
    if (op === "<") return [{ op: "<", ver: lower }];
    if (op === "<=") return [{ op: "<", ver: makeVersion(p.major, p.minor + 1, 0) }];
    if (op === "=" || op === "") {
      return [
        { op: ">=", ver: lower },
        { op: "<", ver: makeVersion(p.major, p.minor + 1, 0) },
      ];
    }
    if (op === "^") {
      const upper =
        p.major > 0
          ? makeVersion(p.major + 1, 0, 0)
          : makeVersion(0, p.minor + 1, 0);
      return [
        { op: ">=", ver: lower },
        { op: "<", ver: upper },
      ];
    }
    return [
      { op: ">=", ver: lower },
      { op: "<", ver: makeVersion(p.major, p.minor + 1, 0) },
    ];
  }
  const lower = makeVersion(p.major, 0, 0);
  if (op === ">=") return [{ op: ">=", ver: lower }];
  if (op === ">") return [{ op: ">=", ver: makeVersion(p.major + 1, 0, 0) }];
  if (op === "<") return [{ op: "<", ver: lower }];
  if (op === "<=") return [{ op: "<", ver: makeVersion(p.major + 1, 0, 0) }];
  return [
    { op: ">=", ver: lower },
    { op: "<", ver: makeVersion(p.major + 1, 0, 0) },
  ];
}

function parseHyphen(lowText: string, highText: string): Constraint[] {
  const message = "invalid range";
  const low = parsePattern(lowText, false, message);
  const high = parsePattern(highText, false, message);
  const lowerVer = makeVersion(low.major, low.minor, low.patch, low.pre);
  const constraints: Constraint[] = [{ op: ">=", ver: lowerVer }];
  if (high.kind === 3) {
    constraints.push({ op: "<=", ver: makeVersion(high.major, high.minor, high.patch, high.pre) });
  } else if (high.kind === 2) {
    constraints.push({ op: "<", ver: makeVersion(high.major, high.minor + 1, 0) });
  } else {
    constraints.push({ op: "<", ver: makeVersion(high.major + 1, 0, 0) });
  }
  return constraints;
}

function parseRange(range: string): Constraint[][] {
  const message = "invalid range";
  if (range.length === 0) invalid(message);
  if (!/^[0-9A-Za-z.*^~<>=|+\- ]+$/.test(range)) invalid(message);
  const sets: Constraint[][] = [];
  for (const rawAlt of range.split("||")) {
    const alt = rawAlt.trim();
    if (alt.length === 0) invalid(message);
    const tokens = alt.split(" ").filter((t) => t.length > 0);
    if (tokens.length === 0) invalid(message);
    const constraints: Constraint[] = [];
    if (tokens.includes("-")) {
      if (tokens.length !== 3 || tokens[1] !== "-") invalid(message);
      constraints.push(...parseHyphen(tokens[0], tokens[2]));
    } else {
      for (const token of tokens) {
        constraints.push(...expandComparator(token));
      }
    }
    sets.push(constraints);
  }
  return sets;
}

function matchesConstraint(v: SemVer, c: Constraint): boolean {
  const cmp = compareVersions(v, c.ver);
  if (c.op === "=") return cmp === 0;
  if (c.op === "<") return cmp < 0;
  if (c.op === "<=") return cmp <= 0;
  if (c.op === ">") return cmp > 0;
  return cmp >= 0;
}

function matchesSet(v: SemVer, set: Constraint[]): boolean {
  for (const c of set) {
    if (!matchesConstraint(v, c)) return false;
  }
  if (v.pre.length > 0) {
    let allowed = false;
    for (const c of set) {
      if (
        c.ver.pre.length > 0 &&
        c.ver.major === v.major &&
        c.ver.minor === v.minor &&
        c.ver.patch === v.patch
      ) {
        allowed = true;
        break;
      }
    }
    if (!allowed) return false;
  }
  return true;
}

export function satisfiesRange(version: string, range: string): boolean {
  const v = parseVersion(version);
  const sets = parseRange(range);
  for (const set of sets) {
    if (matchesSet(v, set)) return true;
  }
  return false;
}
