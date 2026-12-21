import { writeFileSync } from "node:fs";

function safeValue(value, depth = 0) {
  if (value === null) return null;
  const t = typeof value;
  if (t === "string") return value.length > 4000 ? value.slice(0, 4000) + "..." : value;
  if (t === "number" || t === "boolean" || t === "undefined") return value === undefined ? null : value;
  if (t === "bigint") return String(value);
  if (t === "function" || t === "symbol") return String(value);
  if (depth > 3) return "[object]";
  try {
    if (Array.isArray(value)) return value.slice(0, 50).map((v) => safeValue(v, depth + 1));
    const out = {};
    for (const [k, v] of Object.entries(value).slice(0, 50)) out[k] = safeValue(v, depth + 1);
    return out;
  } catch {
    return "[unserializable]";
  }
}

function serializeError(err, depth = 0) {
  if (!err || typeof err !== "object" || depth > 5) return safeValue(err);
  const out = {};
  for (const key of [
    "name",
    "message",
    "code",
    "failureType",
    "operator",
    "actual",
    "expected",
    "generatedMessage",
    "diff",
  ]) {
    if (err[key] !== undefined) out[key] = safeValue(err[key]);
  }
  if (typeof err.stack === "string") out.stack = err.stack.split("\n").slice(0, 10).join("\n");
  if (err.cause !== undefined) out.cause = serializeError(err.cause, depth + 1);
  return out;
}

export default async function* reporter(source) {
  const events = [];
  const summary = { tests: 0, passed: 0, failed: 0 };
  for await (const event of source) {
    if (!event || typeof event !== "object") continue;
    if (event.type === "test:pass" || event.type === "test:fail") {
      const type = event.data?.details?.type;
      const isSuite = type === "suite";
      const rec = {
        type: event.type,
        name: event.data?.name ?? "(unnamed)",
        file: event.data?.file ?? null,
        line: event.data?.line ?? null,
        column: event.data?.column ?? null,
        durationMs: event.data?.details?.duration_ms ?? null,
        isSuite,
        error: event.data?.details?.error ? serializeError(event.data.details.error) : null,
      };
      events.push(rec);
      if (!isSuite) {
        summary.tests += 1;
        if (event.type === "test:pass") summary.passed += 1;
        else summary.failed += 1;
      }
      if (event.type === "test:fail") yield `not ok - ${rec.name}\n`;
    } else if (event.type === "test:summary" && event.data?.counts) {
      // Per-file and global summary events exist; keep the last one that has counts.
      const c = event.data.counts;
      if (typeof c.tests === "number") {
        summary.tests = Math.max(summary.tests, c.tests ?? 0);
      }
    }
  }
  const reportPath = process.env.KRIV_TEST_REPORT;
  if (reportPath) {
    try {
      writeFileSync(reportPath, JSON.stringify({ events, summary }));
    } catch (e) {
      yield `# reporter error: ${String(e)}\n`;
    }
  }
  yield `# tests ${summary.tests} pass ${summary.passed} fail ${summary.failed}\n`;
}
