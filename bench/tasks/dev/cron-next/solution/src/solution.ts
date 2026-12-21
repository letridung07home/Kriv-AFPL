export interface Clock {
  nowMs(): number;
}

const NUMBER_RE = /^(0|[1-9][0-9]*)$/;
const STEP_RE = /^[1-9][0-9]*$/;

function parseField(field: string, min: number, max: number): boolean[] {
  const allowed: boolean[] = new Array<boolean>(max + 1).fill(false);
  const parts = field.split(",");
  if (parts.length === 0) throw new Error("invalid expression");
  for (const item of parts) {
    if (item.length === 0) throw new Error("invalid expression");
    if (item === "*") {
      for (let v = min; v <= max; v += 1) allowed[v] = true;
      continue;
    }
    if (item.startsWith("*/")) {
      const stepText = item.slice(2);
      if (!STEP_RE.test(stepText)) throw new Error("invalid expression");
      const step = Number(stepText);
      for (let v = min; v <= max; v += step) allowed[v] = true;
      continue;
    }
    const rangeStep = /^(\d+)-(\d+)\/(\d+)$/.exec(item);
    if (rangeStep) {
      const aText = rangeStep[1];
      const bText = rangeStep[2];
      const nText = rangeStep[3];
      if (!NUMBER_RE.test(aText) || !NUMBER_RE.test(bText) || !STEP_RE.test(nText)) {
        throw new Error("invalid expression");
      }
      const a = Number(aText);
      const b = Number(bText);
      const step = Number(nText);
      if (a < min || b > max || a > b) throw new Error("invalid expression");
      for (let v = a; v <= b; v += step) allowed[v] = true;
      continue;
    }
    const range = /^(\d+)-(\d+)$/.exec(item);
    if (range) {
      const aText = range[1];
      const bText = range[2];
      if (!NUMBER_RE.test(aText) || !NUMBER_RE.test(bText)) {
        throw new Error("invalid expression");
      }
      const a = Number(aText);
      const b = Number(bText);
      if (a < min || b > max || a > b) throw new Error("invalid expression");
      for (let v = a; v <= b; v += 1) allowed[v] = true;
      continue;
    }
    if (!NUMBER_RE.test(item)) throw new Error("invalid expression");
    const value = Number(item);
    if (value < min || value > max) throw new Error("invalid expression");
    allowed[value] = true;
  }
  return allowed;
}

export function nextRuns(clock: Clock, expression: string, count: number): number[] {
  const trimmed = expression.trim();
  if (trimmed.length === 0) throw new Error("invalid expression");
  const fields = trimmed.split(/\s+/);
  if (fields.length !== 5) throw new Error("invalid expression");
  const minutes = parseField(fields[0], 0, 59);
  const hours = parseField(fields[1], 0, 23);
  const dom = parseField(fields[2], 1, 31);
  const months = parseField(fields[3], 1, 12);
  const dow = parseField(fields[4], 0, 6);

  if (count <= 0) return [];

  const now = clock.nowMs();
  const start = Math.floor(now / 60000) * 60000 + 60000;
  const maxMinutes = 4 * 366 * 24 * 60;
  const end = start + maxMinutes * 60000;

  const results: number[] = [];
  let t = start;
  while (t <= end) {
    const date = new Date(t);
    const month = date.getUTCMonth() + 1;
    const day = date.getUTCDate();
    const weekday = date.getUTCDay();
    if (!months[month] || !dom[day] || !dow[weekday]) {
      t = (Math.floor(t / 86400000) + 1) * 86400000;
      continue;
    }
    const hour = date.getUTCHours();
    if (!hours[hour]) {
      t = (Math.floor(t / 3600000) + 1) * 3600000;
      continue;
    }
    const minute = date.getUTCMinutes();
    if (minutes[minute]) {
      results.push(t);
      if (results.length === count) return results;
    }
    t += 60000;
  }
  throw new Error("no match");
}
