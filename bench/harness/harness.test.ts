import { test } from "node:test";
import assert from "node:assert/strict";
import {
  appendFileSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { analyzeRun } from "./rounds.ts";
import type { RoundRecord } from "./rounds.ts";
import {
  classifyFailureCause,
  failuresFromKrivReport,
  failureFromEvent,
  parseKrivCompileErrors,
  parseKrivTestReport,
  parseTscOutput,
  stripKrivFixes,
} from "./classify.ts";
import {
  computeMetrics,
  renderMarkdown,
  type BenchSummary,
  type TaskReport,
} from "./metrics.ts";
import { buildReportFiles, DEFAULT_RELEASE_TAG, sha256Hex } from "./report.ts";
import { githubToken, publishFullFiles } from "./publish.ts";
import { writeReport } from "./collect.ts";
import {
  assertFixedSetting,
  loadOpenAiConfig,
  manifestMismatches,
  normalizeBaseUrl,
} from "./agent-openai.ts";
import { executeCheck } from "./checker.ts";
import { benchRoot, loadTask } from "./tasks.ts";
import { prepareWorkspace } from "./workspace.ts";
import type { Cause, CheckLogEntry } from "./types.ts";

function makeEntry(
  overrides: Partial<CheckLogEntry> & { checkNumber: number; solutionHash: string; pass: boolean },
): CheckLogEntry {
  const pass = overrides.pass;
  const cause: Cause | null = pass ? null : overrides.cause ?? "test-failure";
  const errorClasses = pass ? [] : overrides.errorClasses ?? ["test:assertion"];
  return {
    at: new Date(Date.UTC(2026, 0, 1, 0, 0, overrides.checkNumber)).toISOString(),
    testsRestored: false,
    cause,
    primaryErrorClass: pass ? null : overrides.primaryErrorClass ?? errorClasses[0] ?? null,
    errorClasses,
    compile: { ok: true, errors: [], rawOutput: "", durationMs: 10 },
    tests: {
      ran: true,
      total: 1,
      passed: pass ? 1 : 0,
      failed: pass ? 0 : 1,
      failures: [],
      rawSummary: "",
      durationMs: 10,
      timedOut: false,
    },
    feedback: pass ? "PASS" : "FAIL",
    totalDurationMs: 20,
    ...overrides,
  };
}

test("analyzeRun counts one fix round for a failed check followed by a pass", () => {
  const analysis = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: false }),
    makeEntry({ checkNumber: 2, solutionHash: "b", pass: true }),
  ]);
  assert.equal(analysis.finalPass, true);
  assert.equal(analysis.fixRounds, 1);
  assert.equal(analysis.rounds.length, 1);
  assert.equal(analysis.rounds[0].cause, "test-failure");
  assert.equal(analysis.rounds[0].fixSuccess, true);
  assert.equal(analysis.rounds[0].checkNumber, 1);
  assert.equal(analysis.rounds[0].nextCheckNumber, 2);
  assert.deepEqual(analysis.protocolNotes, []);
});

test("analyzeRun labels rounds with the cause and classes of the triggering feedback", () => {
  const analysis = analyzeRun([
    makeEntry({
      checkNumber: 1,
      solutionHash: "a",
      pass: false,
      cause: "compile-error-no-fix",
      errorClasses: ["TS2322", "TS2345"],
    }),
    makeEntry({ checkNumber: 2, solutionHash: "b", pass: true }),
  ]);
  assert.equal(analysis.rounds[0].cause, "compile-error-no-fix");
  assert.deepEqual(analysis.rounds[0].errorClasses, ["TS2322", "TS2345"]);
  assert.equal(analysis.rounds[0].primaryErrorClass, "TS2322");
});

test("analyzeRun does not count repeated checks of the same solution", () => {
  const analysis = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: false }),
    makeEntry({ checkNumber: 2, solutionHash: "a", pass: false }),
    makeEntry({ checkNumber: 3, solutionHash: "b", pass: true }),
  ]);
  assert.equal(analysis.fixRounds, 1);
  assert.equal(analysis.rounds[0].checkNumber, 2);
  assert.equal(analysis.versions, 2);
});

test("analyzeRun marks a fix as failed when a new error class appears", () => {
  const analysis = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: false }),
    makeEntry({
      checkNumber: 2,
      solutionHash: "b",
      pass: false,
      cause: "compile-error-no-fix",
      errorClasses: ["TS2322"],
    }),
    makeEntry({ checkNumber: 3, solutionHash: "c", pass: true }),
  ]);
  assert.equal(analysis.fixRounds, 2);
  assert.equal(analysis.rounds[0].fixSuccess, false);
  assert.equal(analysis.rounds[1].fixSuccess, true);
  assert.equal(analysis.rounds[1].cause, "compile-error-no-fix");
});

test("analyzeRun marks a fix as failed when the primary class stays", () => {
  const analysis = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: false }),
    makeEntry({ checkNumber: 2, solutionHash: "b", pass: true }),
  ]);
  assert.equal(analysis.rounds[0].fixSuccess, true);
  const stillFails = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: false }),
    makeEntry({ checkNumber: 2, solutionHash: "b", pass: false }),
  ]);
  assert.equal(stillFails.fixRounds, 1);
  assert.equal(stillFails.rounds[0].fixSuccess, false);
  assert.equal(stillFails.finalPass, false);
});

test("analyzeRun treats edits after a pass as protocol notes, not fix rounds", () => {
  const passedThenEdited = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: true }),
    makeEntry({ checkNumber: 2, solutionHash: "b", pass: true }),
  ]);
  assert.equal(passedThenEdited.finalPass, true);
  assert.equal(passedThenEdited.fixRounds, 0);
  assert.equal(passedThenEdited.rounds.length, 0);
  assert.ok(passedThenEdited.protocolNotes.includes("edit-after-pass@check-2"));

  const passedThenBroke = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: true }),
    makeEntry({ checkNumber: 2, solutionHash: "b", pass: false }),
  ]);
  assert.equal(passedThenBroke.finalPass, false);
  assert.equal(passedThenBroke.fixRounds, 0);
  assert.ok(passedThenBroke.protocolNotes.includes("edit-after-pass@check-2"));
});

test("analyzeRun handles empty logs and test restores", () => {
  assert.deepEqual(analyzeRun([]).protocolNotes, ["no-checks"]);
  const restored = analyzeRun([
    makeEntry({ checkNumber: 1, solutionHash: "a", pass: false, testsRestored: true }),
    makeEntry({ checkNumber: 2, solutionHash: "b", pass: true }),
  ]);
  assert.ok(restored.protocolNotes.includes("tests-edited-restored@check-1"));
});

test("parseTscOutput extracts error codes, positions, and continuation lines", () => {
  const output = [
    "src/solution.ts(12,5): error TS2322: Type 'string' is not assignable to type 'number'.",
    "  Types of property 'x' are incompatible.",
    "src/a.ts(1,1): error TS2304: Cannot find name 'foo'.",
    "error TS5083: Cannot read file.",
    "src/b.ts(2,3): warning TS6133: unused.",
  ].join("\n");
  const errors = parseTscOutput(output);
  assert.equal(errors.length, 3);
  assert.deepEqual(
    { code: errors[0].code, file: errors[0].file, line: errors[0].line, column: errors[0].column },
    { code: "TS2322", file: "src/solution.ts", line: 12, column: 5 },
  );
  assert.match(errors[0].message, /Types of property/);
  assert.deepEqual(
    { code: errors[1].code, file: errors[1].file },
    { code: "TS2304", file: "src/a.ts" },
  );
  assert.equal(errors[2].code, "TS5083");
  assert.equal(errors[2].file, "<global>");
  assert.equal(errors[0].fixState, "no-fix");
});

test("failure classification separates assertions from runtime errors", () => {
  const assertion = failureFromEvent({
    type: "test:fail",
    name: "adds",
    error: {
      code: "ERR_TEST_FAILURE",
      cause: {
        name: "AssertionError",
        message: "3 !== 4",
        code: "ERR_ASSERTION",
        expected: 4,
        actual: 3,
        operator: "strictEqual",
      },
    },
  });
  assert.equal(assertion.kind, "assertion");
  assert.equal(assertion.errorClass, "test:assertion");
  assert.equal(assertion.expected, 4);
  assert.equal(assertion.actual, 3);

  const runtime = failureFromEvent({
    type: "test:fail",
    name: "crashes",
    error: {
      code: "ERR_TEST_FAILURE",
      cause: { name: "TypeError", message: "Cannot read properties of null" },
    },
  });
  assert.equal(runtime.kind, "runtime");
  assert.equal(runtime.errorClass, "runtime:TypeError");
  assert.equal(classifyFailureCause([assertion, runtime]), "runtime-error");
  assert.equal(classifyFailureCause([assertion]), "test-failure");
});

function makeTaskReport(id: string, overrides: Partial<TaskReport>): TaskReport {
  return {
    id,
    title: id,
    difficulty: "medium",
    needs: ["pure"],
    finalPass: true,
    fixRounds: 0,
    versions: 1,
    checks: 1,
    firstDraft: { pass: true, cause: null, primaryErrorClass: null, errorClasses: [] },
    finalCause: null,
    finalErrorClasses: [],
    rounds: [],
    protocolNotes: [],
    timing: {
      preparedAt: null,
      lastCheckAt: null,
      wallClockMs: null,
      checkTimeMs: 20,
      verifyDurationMs: 20,
    },
    finalSolution: [],
    checkLog: [],
    ...overrides,
  };
}

function makeRound(overrides: Partial<RoundRecord>): RoundRecord {
  return {
    round: 1,
    cause: "test-failure",
    primaryErrorClass: "test:assertion",
    errorClasses: ["test:assertion"],
    fixSuccess: true,
    resultPass: true,
    resultCause: null,
    resultErrorClasses: [],
    postPassEdit: false,
    checkNumber: 1,
    nextCheckNumber: 2,
    ...overrides,
  };
}

test("computeMetrics aggregates one-try rate, rounds, and fix success", () => {
  const round = makeRound({});
  const taskA = makeTaskReport("a", {});
  const taskB = makeTaskReport("b", {
    finalPass: true,
    fixRounds: 1,
    versions: 2,
    checks: 2,
    firstDraft: {
      pass: false,
      cause: "test-failure",
      primaryErrorClass: "test:assertion",
      errorClasses: ["test:assertion"],
    },
    rounds: [round],
    checkLog: [
      makeEntry({ checkNumber: 1, solutionHash: "x", pass: false }),
      makeEntry({ checkNumber: 2, solutionHash: "y", pass: true }),
    ],
  });
  const metrics = computeMetrics([taskA, taskB]);
  assert.equal(metrics.tasks, 2);
  assert.equal(metrics.passed, 2);
  assert.equal(metrics.finalPassRate, 1);
  assert.equal(metrics.oneTryRate, 1);
  assert.equal(metrics.meanFixRounds, 0.5);
  assert.equal(metrics.medianFixRounds, 0.5);
  assert.equal(metrics.shareZeroRounds, 0.5);
  assert.equal(metrics.shareTwoPlusRounds, 0);
  assert.equal(metrics.fixRoundsApplied, 1);
  assert.equal(metrics.fixSuccessRate, 1);
  assert.deepEqual(metrics.roundCauses, { "test-failure": 1 });
  assert.equal(metrics.errorClassCosts.length, 1);
  assert.equal(metrics.errorClassCosts[0].errorClass, "test:assertion");
  assert.equal(metrics.errorClassCosts[0].roundsCost, 1);
  assert.equal(metrics.errorClassCosts[0].roundsPrimary, 1);
  assert.equal(metrics.errorClassCosts[0].occurrences, 1);
  assert.equal(metrics.errorClassCosts[0].tasks, 1);
});

test("normalizeBaseUrl accepts API roots and strips endpoint suffixes", () => {
  assert.equal(normalizeBaseUrl("https://openrouter.ai/api/v1/responses"), "https://openrouter.ai/api/v1");
  assert.equal(normalizeBaseUrl("https://api.openai.com/v1/chat/completions/"), "https://api.openai.com/v1");
  assert.equal(normalizeBaseUrl("https://inference.baseten.co/v1/"), "https://inference.baseten.co/v1");
  assert.equal(normalizeBaseUrl("https://example.test/v1"), "https://example.test/v1");
});

test("loadOpenAiConfig enforces the fixed model and thinking setting", () => {
  const base = { KRIV_BENCH_API_KEY: "test-key" };
  const defaults = loadOpenAiConfig(base);
  assert.equal(defaults.model, "hy4-flash");
  assert.equal(defaults.reasoningEffort, "none");
  assert.equal(defaults.baseUrl, "https://api.openai.com/v1");
  const explicit = loadOpenAiConfig({
    ...base,
    KRIV_BENCH_MODEL: "hy4-flash",
    KRIV_BENCH_REASONING_EFFORT: "none",
  });
  assert.equal(explicit.model, "hy4-flash");
  assert.equal(explicit.reasoningEffort, "none");
  const openAiModelIgnored = loadOpenAiConfig({ ...base, OPENAI_MODEL: "claude-haiku-5-5" });
  assert.equal(openAiModelIgnored.model, "hy4-flash");
  const trimmed = loadOpenAiConfig({
    ...base,
    KRIV_BENCH_MODEL: " hy4-flash ",
    KRIV_BENCH_REASONING_EFFORT: " none ",
  });
  assert.equal(trimmed.model, "hy4-flash");
  assert.equal(trimmed.reasoningEffort, "none");
  const blank = loadOpenAiConfig({ ...base, KRIV_BENCH_MODEL: "  ", KRIV_BENCH_REASONING_EFFORT: "" });
  assert.equal(blank.model, "hy4-flash");
  assert.equal(blank.reasoningEffort, "none");
  assert.throws(
    () => loadOpenAiConfig({ ...base, KRIV_BENCH_MODEL: "claude-haiku-5-5" }),
    /KRIV_BENCH_MODEL is "claude-haiku-5-5"\. This benchmark allows only "hy4-flash"/,
  );
  assert.throws(
    () => loadOpenAiConfig({ ...base, KRIV_BENCH_MODEL: "hy4" }),
    /allows only "hy4-flash"/,
  );
  assert.throws(
    () => loadOpenAiConfig({ ...base, KRIV_BENCH_REASONING_EFFORT: "high" }),
    /KRIV_BENCH_REASONING_EFFORT is "high"\. This benchmark allows only "none"/,
  );
  assertFixedSetting(defaults);
  assert.throws(
    () => assertFixedSetting({ model: "claude-haiku-5-5", reasoningEffort: "none" }),
    /Model "claude-haiku-5-5" is not allowed\. This benchmark allows only "hy4-flash"/,
  );
  assert.throws(
    () => assertFixedSetting({ model: "hy4-flash", reasoningEffort: "high" }),
    /Reasoning effort "high" is not allowed\. This benchmark allows only "none"/,
  );
});

test("computeMetrics excludes verification checks from failed-check occurrences", () => {
  const round = makeRound({
    round: 1,
    fixSuccess: false,
    resultPass: false,
    resultCause: "test-failure",
    resultErrorClasses: ["test:assertion"],
  });
  const task = makeTaskReport("verify", {
    finalPass: false,
    fixRounds: 1,
    versions: 2,
    checks: 2,
    firstDraft: {
      pass: false,
      cause: "test-failure",
      primaryErrorClass: "test:assertion",
      errorClasses: ["test:assertion"],
    },
    rounds: [round],
    checkLog: [
      makeEntry({ checkNumber: 1, solutionHash: "x", pass: false }),
      makeEntry({ checkNumber: 2, solutionHash: "y", pass: false }),
      makeEntry({ checkNumber: 3, solutionHash: "y", pass: false, verify: true }),
    ],
  });
  const metrics = computeMetrics([task]);
  const assertion = metrics.errorClassCosts.find((row) => row.errorClass === "test:assertion");
  assert.equal(assertion?.occurrences, 2);
  assert.equal(assertion?.tasks, 1);
});

test("renderMarkdown hides error classes that cost no rounds", () => {
  const round = makeRound({
    round: 1,
    fixSuccess: false,
    resultPass: false,
    resultCause: "compile-error-no-fix",
    resultErrorClasses: ["TS2345"],
  });
  const task = makeTaskReport("zero", {
    finalPass: false,
    fixRounds: 1,
    versions: 2,
    checks: 2,
    firstDraft: {
      pass: false,
      cause: "test-failure",
      primaryErrorClass: "test:assertion",
      errorClasses: ["test:assertion"],
    },
    rounds: [round],
    checkLog: [
      makeEntry({ checkNumber: 1, solutionHash: "x", pass: false }),
      makeEntry({
        checkNumber: 2,
        solutionHash: "y",
        pass: false,
        cause: "compile-error-no-fix",
        errorClasses: ["TS2345"],
      }),
    ],
  });
  const metrics = computeMetrics([task]);
  const markdown = renderMarkdown({
    meta: {
      title: "t",
      runId: "r",
      suite: "dev",
      agent: "a",
      maxFixRounds: 4,
      createdAt: "2026-01-01T00:00:00.000Z",
      collectedAt: "2026-01-01T00:00:01.000Z",
      notes: [],
    },
    metrics,
    tasks: [task],
  });
  const section = markdown.slice(
    markdown.indexOf("## Error classes that cost the most rounds"),
    markdown.indexOf("## Per-task results"),
  );
  assert.match(section, /test:assertion/);
  assert.doesNotMatch(section, /TS2345/);
});

test("parseKrivCompileErrors maps state, message, and fix edits", () => {
  const output = JSON.stringify([
    {
      code: "KRV-E301",
      file: "src/solution.kriv",
      line: 4,
      column: 19,
      state: "no-fix",
      message: "s has type String, found Int",
      found: "Int",
      needed: "String",
    },
    {
      code: "KRV-E205",
      file: "src/solution.kriv",
      line: 3,
      column: 31,
      state: "fix",
      message: "add lists time, but nothing in it needs time.",
      fix: [{ file: "src/solution.kriv", line: 3, column: 30, old: " needs { time }", new: "" }],
    },
    {
      code: "KRV-E318",
      file: "src/solution.kriv",
      line: 8,
      column: 12,
      state: "fix",
      message: "+ joins Strings or adds Ints, not String and Int.",
      fix: [
        { file: "src/solution.kriv", line: 8, column: 12, old: "a + b", new: "a + str.from_int(b)" },
      ],
    },
  ]);
  const errors = parseKrivCompileErrors(output);
  assert.equal(errors.length, 3);
  assert.equal(errors[0].fixState, "no-fix");
  assert.equal(errors[0].fix, undefined);
  assert.equal(errors[1].fixState, "fix");
  assert.equal(errors[1].fix, 'delete " needs { time }" at src/solution.kriv:3:30');
  assert.equal(
    errors[2].fix,
    'replace "a + b" with "a + str.from_int(b)" at src/solution.kriv:8:12',
  );
  assert.deepEqual(parseKrivCompileErrors("[]"), []);
  assert.deepEqual(parseKrivCompileErrors("not json"), []);
});

test("failuresFromKrivReport maps test codes to assertion and runtime classes", () => {
  const report = parseKrivTestReport(
    JSON.stringify({
      ok: false,
      tests: [
        { name: "passes", file: "tests/solution.test.kriv", line: 2, status: "pass" },
        {
          name: "adds",
          file: "tests/solution.test.kriv",
          line: 5,
          status: "fail",
          failures: [
            {
              code: "KRV-T001",
              message: "assertion failed",
              line: 6,
              expected: "5",
              actual: "-1",
              path: "[1]",
            },
          ],
        },
        {
          name: "boom",
          file: "tests/solution.test.kriv",
          line: 9,
          status: "fail",
          failures: [
            {
              code: "KRV-T004",
              message: "unexpected runtime failure",
              line: 10,
              actual: "KRV-R002: division by zero",
              detail: "KRV-R002 division by zero; stack: boom",
            },
          ],
        },
      ],
    }),
  );
  assert.ok(report);
  const failures = failuresFromKrivReport(report);
  assert.equal(failures.length, 2);
  assert.equal(failures[0].kind, "assertion");
  assert.equal(failures[0].errorClass, "KRV-T001");
  assert.equal(failures[0].expected, "5");
  assert.equal(failures[0].actual, "-1");
  assert.equal(failures[0].path, "[1]");
  assert.equal(failures[0].stack, "tests/solution.test.kriv:6");
  assert.equal(failures[1].kind, "runtime");
  assert.equal(failures[1].errorClass, "KRV-R002");
  assert.match(failures[1].message, /division by zero/);
  assert.equal(classifyFailureCause(failures), "runtime-error");
  assert.equal(parseKrivTestReport(""), null);
});

test("renderMarkdown labels the Kriv language baseline", () => {
  const markdown = renderMarkdown({
    meta: {
      title: "k",
      runId: "r",
      suite: "dev",
      language: "kriv",
      agent: "a",
      maxFixRounds: 4,
      createdAt: "2026-01-01T00:00:00.000Z",
      collectedAt: "2026-01-01T00:00:01.000Z",
      notes: [],
    },
    metrics: computeMetrics([makeTaskReport("a", {})]),
    tasks: [makeTaskReport("a", {})],
  });
  assert.match(markdown, /Language baseline \| Kriv v0/);
  assert.match(markdown, /Kriv baseline/);
  assert.doesNotMatch(markdown, /TypeScript \(Node\.js 24/);
});

test("renderMarkdown records the reasoning effort, concurrency, and fix-patch mode", () => {
  const task = makeTaskReport("a", {});
  const baseMeta = {
    title: "t",
    runId: "r",
    suite: "dev",
    agent: "a",
    maxFixRounds: 4,
    createdAt: "2026-01-01T00:00:00.000Z",
    collectedAt: "2026-01-01T00:00:01.000Z",
    notes: [],
  };
  const withSettings = renderMarkdown({
    meta: { ...baseMeta, reasoningEffort: "none", concurrency: 4, noFix: false },
    metrics: computeMetrics([task]),
    tasks: [task],
  });
  assert.match(withSettings, /\| Reasoning effort \| none \|/);
  assert.match(withSettings, /\| Concurrency \| 4 \|/);
  assert.match(withSettings, /\| Fix patches \| offered \|/);
  const noFixRun = renderMarkdown({
    meta: { ...baseMeta, reasoningEffort: "none", concurrency: 4, noFix: true },
    metrics: computeMetrics([task]),
    tasks: [task],
  });
  assert.match(noFixRun, /\| Fix patches \| removed \(no-fix run\) \|/);
  const unset = renderMarkdown({
    meta: { ...baseMeta, reasoningEffort: null },
    metrics: computeMetrics([task]),
    tasks: [task],
  });
  assert.match(unset, /\| Reasoning effort \| unset \(provider default\) \|/);
  assert.match(unset, /\| Concurrency \| n\/a \|/);
  assert.match(unset, /\| Fix patches \| n\/a \|/);
});

test("manifestMismatches enforces run settings and accepts old manifests without new fields", () => {
  const prior = {
    runId: "kriv-dev-hy4-flash-nothinking",
    suite: "dev",
    language: "kriv" as const,
    agent: "openai-compatible",
    model: "hy4-flash",
    reasoningEffort: "none",
    concurrency: 4,
    maxFixRounds: 4,
    createdAt: "2026-01-01T00:00:00.000Z",
    tasks: [],
  };
  const current = {
    runId: "kriv-dev-hy4-flash-nothinking",
    suite: "dev",
    language: "kriv" as const,
    model: "hy4-flash",
    reasoningEffort: "none",
    concurrency: 4,
    noFix: false,
    maxFixRounds: 4,
  };
  assert.deepEqual(manifestMismatches(prior, current), []);
  assert.deepEqual(
    manifestMismatches(prior, { ...current, model: "other-model", reasoningEffort: null, concurrency: 2 }),
    ["model hy4-flash != other-model", "reasoningEffort none != (unset)", "concurrency 4 != 2"],
  );
  assert.deepEqual(manifestMismatches(prior, { ...current, noFix: true }), ["noFix false != true"]);
  const legacy = { ...prior, reasoningEffort: undefined, concurrency: undefined, noFix: undefined };
  assert.deepEqual(manifestMismatches(legacy, { ...current, reasoningEffort: null }), []);
});

test("stripKrivFixes removes the fix state and patch from every error", () => {
  const errors = parseKrivCompileErrors(
    JSON.stringify([
      {
        code: "KRV-E318",
        file: "src/solution.kriv",
        line: 8,
        column: 12,
        state: "fix",
        message: "+ joins Strings or adds Ints, not String and Int.",
        fix: [
          { file: "src/solution.kriv", line: 8, column: 12, old: "a + b", new: "a + str.from_int(b)" },
        ],
      },
      {
        code: "KRV-E007",
        file: "src/solution.kriv",
        line: 2,
        column: 1,
        state: "no-fix",
        message: "expected top-level declaration, found }",
      },
    ]),
  );
  assert.equal(errors[0].fixState, "fix");
  assert.ok(errors[0].fix);
  const stripped = stripKrivFixes(errors);
  assert.equal(stripped.length, 2);
  assert.ok(stripped.every((e) => e.fixState === "no-fix" && e.fix === undefined));
  assert.equal(stripped[0].code, "KRV-E318");
  assert.equal(stripped[0].message, errors[0].message);
});

test("computeMetrics splits round cost across error classes", () => {
  const round = makeRound({
    round: 1,
    cause: "compile-error-no-fix",
    primaryErrorClass: "TS2322",
    errorClasses: ["TS2322", "TS2345"],
    fixSuccess: false,
    resultPass: false,
    resultCause: "compile-error-no-fix",
    resultErrorClasses: ["TS2322", "TS2345"],
  });
  const task = makeTaskReport("c", {
    finalPass: false,
    fixRounds: 1,
    versions: 2,
    checks: 2,
    firstDraft: {
      pass: false,
      cause: "compile-error-no-fix",
      primaryErrorClass: "TS2322",
      errorClasses: ["TS2322", "TS2345"],
    },
    rounds: [round],
    checkLog: [
      makeEntry({
        checkNumber: 1,
        solutionHash: "x",
        pass: false,
        cause: "compile-error-no-fix",
        errorClasses: ["TS2322", "TS2345"],
      }),
      makeEntry({
        checkNumber: 2,
        solutionHash: "y",
        pass: false,
        cause: "compile-error-no-fix",
        errorClasses: ["TS2322", "TS2345"],
      }),
    ],
  });
  const metrics = computeMetrics([task]);
  assert.equal(metrics.oneTryRate, 0);
  assert.equal(metrics.finalPassRate, 0);
  assert.equal(metrics.fixSuccessRate, 0);
  const ts2322 = metrics.errorClassCosts.find((row) => row.errorClass === "TS2322");
  const ts2345 = metrics.errorClassCosts.find((row) => row.errorClass === "TS2345");
  assert.equal(ts2322?.roundsCost, 0.5);
  assert.equal(ts2322?.roundsPrimary, 1);
  assert.equal(ts2345?.roundsCost, 0.5);
  assert.equal(ts2345?.roundsPrimary, 0);
  assert.equal(ts2345?.occurrences, 2);
});

test("buildReportFiles keeps a small summary and hashes the full report", () => {
  const full: BenchSummary = {
    meta: {
      title: "t",
      runId: "r",
      suite: "dev",
      agent: "a",
      maxFixRounds: 4,
      createdAt: "2026-01-01T00:00:00.000Z",
      collectedAt: "2026-01-01T00:00:01.000Z",
      notes: [],
    },
    metrics: computeMetrics([makeTaskReport("a", {})]),
    tasks: [makeTaskReport("a", {})],
  };
  const files = buildReportFiles(full, "/tmp/reports/v1/phase1/demo-hy4-flash-nothinking");
  assert.equal(files.fullJson, JSON.stringify(full, null, 2) + "\n");
  assert.equal(files.summary.meta.runId, "r");
  assert.equal(files.summary.metrics.oneTryRate, 1);
  assert.equal("tasks" in files.summary, false);
  assert.equal(
    files.summary.fullReport.url,
    `https://github.com/letridung07home/Kriv-AFPL/releases/download/${DEFAULT_RELEASE_TAG}/demo-hy4-flash-nothinking.full.json`,
  );
  assert.equal(files.summary.fullReport.bytes, Buffer.byteLength(files.fullJson, "utf8"));
  assert.equal(files.summary.fullReport.sha256, sha256Hex(files.fullJson));
  const parsed = JSON.parse(files.summaryJson) as Record<string, unknown>;
  assert.deepEqual(Object.keys(parsed), ["meta", "metrics", "fullReport"]);
});

test("renderMarkdown links the full report when tasks are not included", () => {
  const full: BenchSummary = {
    meta: {
      title: "t",
      runId: "r",
      suite: "dev",
      agent: "a",
      maxFixRounds: 4,
      createdAt: "2026-01-01T00:00:00.000Z",
      collectedAt: "2026-01-01T00:00:01.000Z",
      notes: [],
    },
    metrics: computeMetrics([makeTaskReport("a", {})]),
    tasks: [makeTaskReport("a", {})],
  };
  const { summary } = buildReportFiles(full, "/tmp/out/demo");
  const markdown = renderMarkdown(summary);
  assert.match(markdown, /\| One-try rate \| 100\.0% \(1\/1\) \|/);
  assert.match(
    markdown,
    /Per-task results, check logs, and final solutions are in the \[full report\]\(https:\/\/github\.com\/letridung07home\/Kriv-AFPL\/releases\/download\/bench-runs\/demo\.full\.json\)\./,
  );
  assert.doesNotMatch(markdown, /\| Task \| Needs \|/);
});

test("publishFullFiles creates the release, uploads, skips matching files, and replaces changed files", async () => {
  const tmp = mkdtempSync(path.join(os.tmpdir(), "kriv-publish-test-"));
  try {
    const file = path.join(tmp, "demo.full.json");
    writeFileSync(file, "{\"tasks\":[]}\n", "utf8");
    const calls: string[] = [];
    let release: { id: number; upload_url: string } | null = null;
    const assets: { id: number; name: string; size: number; digest: string; browser_download_url: string }[] = [];
    const json = (body: unknown, status: number) =>
      new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });
    const fakeFetch = (async (input: string | URL | Request, init?: RequestInit) => {
      const url = String(input);
      const method = (init?.method ?? "GET").toUpperCase();
      calls.push(`${method} ${url}`);
      if (method === "GET" && url.endsWith("/releases/tags/bench-runs")) {
        if (!release) return json({ message: "Not Found" }, 404);
        return json({ ...release, assets }, 200);
      }
      if (method === "POST" && url.endsWith("/releases")) {
        release = {
          id: 1,
          upload_url: "https://uploads.github.com/repos/x/y/releases/1/assets{?name,label}",
        };
        return json(release, 201);
      }
      if (method === "POST" && url.startsWith("https://uploads.github.com/")) {
        const body = Buffer.from(init?.body as Uint8Array);
        const name = new URL(url).searchParams.get("name") ?? "";
        const asset = {
          id: assets.length + 1,
          name,
          size: body.length,
          digest: `sha256:${sha256Hex(body)}`,
          browser_download_url: `https://github.com/x/y/releases/download/bench-runs/${name}`,
        };
        assets.push(asset);
        return json(asset, 201);
      }
      if (method === "DELETE" && url.includes("/releases/assets/")) {
        const id = Number(url.split("/").pop());
        const index = assets.findIndex((asset) => asset.id === id);
        if (index >= 0) assets.splice(index, 1);
        return new Response(null, { status: 204 });
      }
      throw new Error(`unexpected fetch: ${method} ${url}`);
    }) as typeof fetch;

    const first = await publishFullFiles({ files: [file], token: "t", fetchImpl: fakeFetch });
    assert.equal(first.length, 1);
    assert.equal(first[0].status, "uploaded");
    assert.equal(first[0].asset, "demo.full.json");
    assert.equal(first[0].url, "https://github.com/x/y/releases/download/bench-runs/demo.full.json");
    assert.ok(calls.includes("POST https://api.github.com/repos/letridung07home/Kriv-AFPL/releases"));
    assert.ok(
      calls.includes(
        "POST https://uploads.github.com/repos/x/y/releases/1/assets?name=demo.full.json",
      ),
    );

    const second = await publishFullFiles({ files: [file], token: "t", fetchImpl: fakeFetch });
    assert.equal(second[0].status, "skipped");

    writeFileSync(file, "{\"tasks\":[1]}\n", "utf8");
    await assert.rejects(
      publishFullFiles({ files: [file], token: "t", fetchImpl: fakeFetch }),
      /exists with a different digest; pass --replace/,
    );
    const replaced = await publishFullFiles({
      files: [file],
      token: "t",
      replace: true,
      fetchImpl: fakeFetch,
    });
    assert.equal(replaced[0].status, "replaced");
    assert.equal(assets.length, 1);
    assert.equal(assets[0].digest, `sha256:${sha256Hex(readFileSync(file))}`);
    await assert.rejects(
      publishFullFiles({ files: [path.join(tmp, "summary.json")], token: "t", fetchImpl: fakeFetch }),
      /expected \*\.full\.json/,
    );
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test("writeReport uploads the full report before writing the summary when a token is set", async () => {
  const full: BenchSummary = {
    meta: {
      title: "t",
      runId: "r",
      suite: "dev",
      agent: "a",
      maxFixRounds: 4,
      createdAt: "2026-01-01T00:00:00.000Z",
      collectedAt: "2026-01-01T00:00:01.000Z",
      notes: [],
    },
    metrics: computeMetrics([makeTaskReport("a", {})]),
    tasks: [makeTaskReport("a", {})],
  };
  const tmp = mkdtempSync(path.join(os.tmpdir(), "kriv-write-report-test-"));
  const json = (body: unknown, status: number) =>
    new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });
  try {
    const uploads: string[] = [];
    const fakeFetch = (async (input: string | URL | Request, init?: RequestInit) => {
      const url = String(input);
      const method = (init?.method ?? "GET").toUpperCase();
      if (method === "GET" && url.endsWith("/releases/tags/bench-runs")) {
        return json(
          {
            upload_url: "https://uploads.github.com/repos/x/y/releases/1/assets{?name,label}",
            assets: [],
          },
          200,
        );
      }
      if (method === "POST" && url.startsWith("https://uploads.github.com/")) {
        uploads.push(url);
        const body = Buffer.from(init?.body as Uint8Array);
        return json(
          {
            id: 1,
            name: "demo.full.json",
            digest: `sha256:${sha256Hex(body)}`,
            browser_download_url:
              "https://github.com/letridung07home/Kriv-AFPL/releases/download/bench-runs/demo.full.json",
          },
          201,
        );
      }
      throw new Error(`unexpected fetch: ${method} ${url}`);
    }) as typeof fetch;

    const online = path.join(tmp, "online", "demo");
    await writeReport(full, online, { token: "t", fetchImpl: fakeFetch });
    assert.equal(uploads.length, 1);
    assert.ok(uploads[0].endsWith("?name=demo.full.json"));
    const summary = JSON.parse(readFileSync(`${online}.json`, "utf8")) as {
      fullReport: { url: string; sha256: string };
    };
    assert.equal(
      summary.fullReport.url,
      "https://github.com/letridung07home/Kriv-AFPL/releases/download/bench-runs/demo.full.json",
    );
    assert.equal(summary.fullReport.sha256, sha256Hex(readFileSync(`${online}.full.json`)));
    assert.ok(existsSync(`${online}.md`));

    const noNetwork = (async () => {
      throw new Error("network should not be called without a token");
    }) as typeof fetch;
    const offline = path.join(tmp, "offline", "demo");
    await writeReport(full, offline, { fetchImpl: noNetwork });
    assert.ok(existsSync(`${offline}.json`));
    assert.ok(existsSync(`${offline}.full.json`));
    assert.ok(existsSync(`${offline}.md`));

    const failingFetch = (async () =>
      new Response("server error", { status: 500, statusText: "Internal Server Error" })) as typeof fetch;
    const failedPrefix = path.join(tmp, "failed", "demo");
    await assert.rejects(
      writeReport(full, failedPrefix, { token: "t", fetchImpl: failingFetch }),
      /Cannot read release bench-runs/,
    );
    assert.ok(existsSync(`${failedPrefix}.full.json`));
    assert.ok(existsSync(`${failedPrefix}.md`));
    assert.equal(existsSync(`${failedPrefix}.json`), false);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test("githubToken reads GITHUB_TOKEN, then GH_TOKEN, and ignores blanks", () => {
  assert.equal(githubToken({ GITHUB_TOKEN: " ght ", GH_TOKEN: "gh" }), "ght");
  assert.equal(githubToken({ GITHUB_TOKEN: "  ", GH_TOKEN: " gh " }), "gh");
  assert.equal(githubToken({}), undefined);
});

function listResultJsonFiles(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) out.push(...listResultJsonFiles(full));
    else if (entry.name.endsWith(".json") && !entry.name.endsWith(".full.json")) out.push(full);
  }
  return out;
}

test("kept result JSON files are small summaries that point to the full report release", () => {
  const files = listResultJsonFiles(path.join(benchRoot(), "results"));
  assert.ok(files.length > 0);
  for (const file of files) {
    const summary = JSON.parse(readFileSync(file, "utf8")) as {
      meta?: unknown;
      metrics?: unknown;
      fullReport?: { url?: string; bytes?: number; sha256?: string };
      tasks?: unknown;
    };
    assert.equal("tasks" in summary, false, `${file} must not hold per-task data`);
    assert.ok(summary.meta && summary.metrics, `${file} must have meta and metrics`);
    assert.ok(summary.fullReport, `${file} must have fullReport`);
    const name = path.basename(file, ".json");
    assert.equal(
      summary.fullReport.url,
      `https://github.com/letridung07home/Kriv-AFPL/releases/download/${DEFAULT_RELEASE_TAG}/${name}.full.json`,
    );
    assert.match(summary.fullReport.sha256 ?? "", /^[0-9a-f]{64}$/);
    assert.ok(Number.isInteger(summary.fullReport.bytes) && (summary.fullReport.bytes ?? 0) > 0);
    assert.ok(existsSync(file.replace(/\.json$/, ".md")), `${file} needs its .md report`);
  }
});

const krivRepo = path.resolve(benchRoot(), "..");
const krivBuilt =
  existsSync(path.join(krivRepo, "kriv", "target", "release", "kriv")) ||
  existsSync(path.join(krivRepo, "kriv", "target", "debug", "kriv"));

test(
  "executeCheck reads noFix from workspace meta and strips fixes in verification",
  { skip: krivBuilt ? false : "kriv binary is not built" },
  async () => {
    const task = loadTask(path.join(benchRoot(), "tasks", "dev", "eval-expr"), "kriv");
    const tmp = mkdtempSync(path.join(os.tmpdir(), "kriv-nofix-test-"));
    try {
      const noFixWs = path.join(tmp, "nofix");
      const fixWs = path.join(tmp, "fix");
      prepareWorkspace(task, noFixWs, 4, { noFix: true });
      prepareWorkspace(task, fixWs, 4);
      const broken = `\nfn broken_add() -> String {\n  let a = "x"\n  let b = 1\n  return a + b\n}\n`;
      appendFileSync(path.join(noFixWs, "src", "solution.kriv"), broken);
      appendFileSync(path.join(fixWs, "src", "solution.kriv"), broken);
      // No noFix option here: this is the collect/verify call shape.
      const noFixExec = await executeCheck(task, noFixWs, {
        benchRoot: benchRoot(),
        checkNumber: 1,
      });
      assert.equal(noFixExec.result.cause, "compile-error-no-fix");
      assert.ok(noFixExec.result.compile.errors.length > 0);
      assert.ok(
        noFixExec.result.compile.errors.every((e) => e.fixState === "no-fix" && e.fix === undefined),
      );
      assert.doesNotMatch(noFixExec.result.feedback, /fix: /);
      assert.ok(!noFixExec.result.compile.rawOutput.includes('"state":"fix"'));
      assert.ok(!noFixExec.result.compile.rawOutput.includes('"fix":'));
      const fixExec = await executeCheck(task, fixWs, { benchRoot: benchRoot(), checkNumber: 1 });
      assert.equal(fixExec.result.cause, "compile-error-with-fix");
      assert.ok(
        fixExec.result.compile.errors.some((e) => e.fixState === "fix" && e.fix !== undefined),
      );
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  },
);
