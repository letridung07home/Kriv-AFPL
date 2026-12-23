interface BodyLine {
  kind: "context" | "delete" | "add";
  text: string;
  oldMarked: boolean;
  newMarked: boolean;
  marked: boolean;
}

interface Hunk {
  oldStart: number;
  oldCount: number;
  newStart: number;
  newCount: number;
  lines: BodyLine[];
}

interface OutLine {
  text: string;
  noNewline: boolean;
}

function fail(message: string): never {
  throw new Error(message);
}

function splitLines(text: string): string[] {
  if (text.length === 0) return [];
  const parts = text.split("\n");
  if (parts[parts.length - 1] === "") parts.pop();
  return parts;
}

function hasTrailingNewline(text: string): boolean {
  return text.length > 0 && text[text.length - 1] === "\n";
}

function parseNumber(text: string): number | null {
  if (!/^(0|[1-9][0-9]*)$/.test(text)) return null;
  const n = Number(text);
  if (!Number.isSafeInteger(n)) return null;
  return n;
}

function parseHunkHeader(line: string): Omit<Hunk, "lines"> {
  const m = /^@@ -([0-9]+)(?:,([0-9]+))? \+([0-9]+)(?:,([0-9]+))? @@(?: .*)?$/.exec(line);
  if (!m) fail("invalid patch");
  const oldStart = parseNumber(m[1]);
  const oldCount = m[2] === undefined ? 1 : parseNumber(m[2]);
  const newStart = parseNumber(m[3]);
  const newCount = m[4] === undefined ? 1 : parseNumber(m[4]);
  if (oldStart === null || oldCount === null || newStart === null || newCount === null) {
    fail("invalid patch");
  }
  return { oldStart, oldCount, newStart, newCount };
}

function parsePatch(patch: string): Hunk[] {
  const patchLines = splitLines(patch);
  const hunks: Hunk[] = [];
  let headerSeen = false;
  let i = 0;
  while (i < patchLines.length) {
    const line = patchLines[i];
    if (line === "") {
      i += 1;
      continue;
    }
    if (line.startsWith("--- ")) {
      if (headerSeen || hunks.length > 0) fail("invalid patch");
      if (i + 1 >= patchLines.length || !patchLines[i + 1].startsWith("+++ ")) {
        fail("invalid patch");
      }
      headerSeen = true;
      i += 2;
      continue;
    }
    if (line.startsWith("+++ ")) fail("invalid patch");
    if (line.startsWith("@")) {
      const head = parseHunkHeader(line);
      i += 1;
      const body: BodyLine[] = [];
      while (i < patchLines.length) {
        const bl = patchLines[i];
        if (bl === "") {
          i += 1;
          continue;
        }
        if (bl.startsWith("@")) break;
        if (bl === "\\ No newline at end of file") {
          if (body.length === 0) fail("invalid patch");
          const last = body[body.length - 1];
          if (last.marked) fail("invalid patch");
          last.marked = true;
          if (last.kind === "context" || last.kind === "delete") last.oldMarked = true;
          if (last.kind === "context" || last.kind === "add") last.newMarked = true;
          i += 1;
          continue;
        }
        const ch = bl[0];
        let kind: BodyLine["kind"];
        if (ch === " ") kind = "context";
        else if (ch === "-") kind = "delete";
        else if (ch === "+") kind = "add";
        else fail("invalid patch");
        body.push({
          kind,
          text: bl.slice(1),
          oldMarked: false,
          newMarked: false,
          marked: false,
        });
        i += 1;
      }
      let oldLines = 0;
      let newLines = 0;
      let lastOld = -1;
      let lastNew = -1;
      for (let j = 0; j < body.length; j += 1) {
        const b = body[j];
        if (b.kind !== "add") {
          oldLines += 1;
          lastOld = j;
        }
        if (b.kind !== "delete") {
          newLines += 1;
          lastNew = j;
        }
      }
      if (oldLines !== head.oldCount || newLines !== head.newCount) fail("invalid patch");
      for (let j = 0; j < body.length; j += 1) {
        const b = body[j];
        if (b.oldMarked && j !== lastOld) fail("invalid patch");
        if (b.newMarked && j !== lastNew) fail("invalid patch");
      }
      hunks.push({ ...head, lines: body });
      continue;
    }
    fail("invalid patch");
  }
  return hunks;
}

export function applyUnifiedDiff(original: string, patch: string): string {
  const hunks = parsePatch(patch);
  const orig = splitLines(original);
  const origTrailing = hasTrailingNewline(original);
  const out: OutLine[] = [];
  let cursor = 0;
  let prevEnd = 0;

  for (const hunk of hunks) {
    const oldCount = hunk.oldCount;
    const base = oldCount === 0 ? hunk.oldStart : hunk.oldStart - 1;
    if (base < 0 || base + oldCount > orig.length) fail("hunk out of range");
    if (base < prevEnd) fail("overlapping hunks");

    const oldLines: { text: string; marked: boolean }[] = [];
    for (const b of hunk.lines) {
      if (b.kind === "context" || b.kind === "delete") {
        oldLines.push({ text: b.text, marked: b.oldMarked });
      }
    }
    for (let k = 0; k < oldLines.length; k += 1) {
      const idx = base + k;
      const expectedNoNewline = idx === orig.length - 1 && !origTrailing;
      const line = oldLines[k];
      if (line.text !== orig[idx]) fail(`context mismatch at line ${idx + 1}`);
      if (line.marked !== expectedNoNewline) {
        if (line.marked && idx !== orig.length - 1) fail("invalid patch");
        fail(`context mismatch at line ${idx + 1}`);
      }
    }

    for (let j = cursor; j < base; j += 1) {
      out.push({ text: orig[j], noNewline: j === orig.length - 1 && !origTrailing });
    }
    for (const b of hunk.lines) {
      if (b.kind === "context" || b.kind === "add") {
        out.push({ text: b.text, noNewline: b.newMarked });
      }
    }
    cursor = base + oldCount;
    prevEnd = base + oldCount;
  }

  for (let j = cursor; j < orig.length; j += 1) {
    out.push({ text: orig[j], noNewline: j === orig.length - 1 && !origTrailing });
  }
  for (let j = 0; j + 1 < out.length; j += 1) {
    if (out[j].noNewline) fail("invalid patch");
  }
  if (out.length === 0) return "";
  const joined = out.map((line) => line.text).join("\n");
  return out[out.length - 1].noNewline ? joined : `${joined}\n`;
}
