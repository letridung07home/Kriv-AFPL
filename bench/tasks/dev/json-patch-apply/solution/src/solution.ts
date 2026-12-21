export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export interface PatchOp {
  op: string;
  path: string;
  from?: string;
  value?: JsonValue;
}

export type PatchResult =
  | { ok: true; value: JsonValue }
  | { ok: false; error: string };

function raise(error: string): never {
  throw { __patchError: error };
}

function errorOf(err: unknown): string | null {
  if (typeof err === "object" && err !== null && "__patchError" in err) {
    const value = (err as { __patchError?: unknown }).__patchError;
    if (typeof value === "string") return value;
  }
  return null;
}

function isPlainObject(value: JsonValue): value is { [key: string]: JsonValue } {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function deepClone(value: JsonValue): JsonValue {
  if (Array.isArray(value)) {
    return value.map((item) => deepClone(item));
  }
  if (isPlainObject(value)) {
    const out: { [key: string]: JsonValue } = {};
    for (const key of Object.keys(value)) {
      out[key] = deepClone(value[key]);
    }
    return out;
  }
  return value;
}

function parsePointer(pointer: string, dashAllowed: boolean): string[] {
  if (typeof pointer !== "string") raise("invalid pointer");
  if (pointer === "") return [];
  if (!pointer.startsWith("/")) raise("invalid pointer");
  const rawTokens = pointer.slice(1).split("/");
  const tokens: string[] = [];
  for (let i = 0; i < rawTokens.length; i += 1) {
    const raw = rawTokens[i];
    let decoded = "";
    for (let j = 0; j < raw.length; j += 1) {
      const ch = raw[j];
      if (ch === "~") {
        const next = raw[j + 1];
        if (next === "0") {
          decoded += "~";
          j += 1;
        } else if (next === "1") {
          decoded += "/";
          j += 1;
        } else {
          raise("invalid pointer");
        }
      } else {
        decoded += ch;
      }
    }
    if (decoded === "-" && !(dashAllowed && i === rawTokens.length - 1)) {
      raise("invalid pointer");
    }
    tokens.push(decoded);
  }
  return tokens;
}

function parseArrayIndex(token: string): number {
  if (!/^(0|[1-9][0-9]*)$/.test(token)) raise("invalid pointer");
  return Number(token);
}

function getAt(root: JsonValue, tokens: string[]): JsonValue {
  let current: JsonValue = root;
  for (const token of tokens) {
    if (Array.isArray(current)) {
      if (token === "-") raise("invalid pointer");
      const index = parseArrayIndex(token);
      if (index >= current.length) raise("not found");
      current = current[index];
    } else if (isPlainObject(current)) {
      if (!Object.prototype.hasOwnProperty.call(current, token)) raise("not found");
      current = current[token];
    } else {
      raise("not found");
    }
  }
  return current;
}

function addAt(root: JsonValue, tokens: string[], value: JsonValue): JsonValue {
  if (tokens.length === 0) return deepClone(value);
  const parentTokens = tokens.slice(0, -1);
  const last = tokens[tokens.length - 1];
  const parent = getAt(root, parentTokens);
  if (Array.isArray(parent)) {
    if (last === "-") {
      parent.push(deepClone(value));
      return root;
    }
    const index = parseArrayIndex(last);
    if (index > parent.length) raise("index out of range");
    parent.splice(index, 0, deepClone(value));
    return root;
  }
  if (isPlainObject(parent)) {
    parent[last] = deepClone(value);
    return root;
  }
  raise("not found");
}

function removeAt(root: JsonValue, tokens: string[]): JsonValue {
  if (tokens.length === 0) raise("invalid operation");
  const parentTokens = tokens.slice(0, -1);
  const last = tokens[tokens.length - 1];
  const parent = getAt(root, parentTokens);
  if (Array.isArray(parent)) {
    if (last === "-") raise("invalid pointer");
    const index = parseArrayIndex(last);
    if (index >= parent.length) raise("not found");
    parent.splice(index, 1);
    return root;
  }
  if (isPlainObject(parent)) {
    if (!Object.prototype.hasOwnProperty.call(parent, last)) raise("not found");
    delete parent[last];
    return root;
  }
  raise("not found");
}

function replaceAt(root: JsonValue, tokens: string[], value: JsonValue): JsonValue {
  if (tokens.length === 0) return deepClone(value);
  const parentTokens = tokens.slice(0, -1);
  const last = tokens[tokens.length - 1];
  const parent = getAt(root, parentTokens);
  if (Array.isArray(parent)) {
    if (last === "-") raise("invalid pointer");
    const index = parseArrayIndex(last);
    if (index >= parent.length) raise("not found");
    parent[index] = deepClone(value);
    return root;
  }
  if (isPlainObject(parent)) {
    if (!Object.prototype.hasOwnProperty.call(parent, last)) raise("not found");
    parent[last] = deepClone(value);
    return root;
  }
  raise("not found");
}

function isProperPrefix(prefix: string[], tokens: string[]): boolean {
  if (prefix.length >= tokens.length) return false;
  for (let i = 0; i < prefix.length; i += 1) {
    if (prefix[i] !== tokens[i]) return false;
  }
  return true;
}

export function applyPatch(doc: JsonValue, ops: PatchOp[]): PatchResult {
  let working = deepClone(doc);
  try {
    for (const op of ops) {
      const name = op.op;
      if (
        name !== "add" &&
        name !== "remove" &&
        name !== "replace" &&
        name !== "copy" &&
        name !== "move"
      ) {
        raise("invalid operation");
      }
      const needsValue = name === "add" || name === "replace";
      if (needsValue && !("value" in op)) raise("invalid operation");
      const needsFrom = name === "copy" || name === "move";
      if (needsFrom && typeof op.from !== "string") raise("invalid operation");

      const destinationDashAllowed = name === "add" || name === "copy" || name === "move";
      const pathTokens = parsePointer(op.path, destinationDashAllowed);
      let fromTokens: string[] | null = null;
      if (needsFrom) {
        fromTokens = parsePointer(op.from as string, false);
      }
      if (name === "move" && fromTokens !== null && isProperPrefix(fromTokens, pathTokens)) {
        raise("move into child");
      }

      if (name === "add") {
        working = addAt(working, pathTokens, op.value as JsonValue);
      } else if (name === "replace") {
        working = replaceAt(working, pathTokens, op.value as JsonValue);
      } else if (name === "remove") {
        working = removeAt(working, pathTokens);
      } else if (name === "copy") {
        const source = getAt(working, fromTokens as string[]);
        const copied = deepClone(source);
        working = addAt(working, pathTokens, copied);
      } else {
        const tokens = fromTokens as string[];
        const source = getAt(working, tokens);
        working = removeAt(working, tokens);
        working = addAt(working, pathTokens, source);
      }
    }
    return { ok: true, value: working };
  } catch (err) {
    const message = errorOf(err);
    if (message !== null) return { ok: false, error: message };
    throw err;
  }
}
