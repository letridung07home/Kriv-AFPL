import type { Cause, CheckLogEntry } from "./types.ts";

export interface RoundRecord {
  round: number;
  cause: Cause | null;
  primaryErrorClass: string | null;
  errorClasses: string[];
  fixSuccess: boolean;
  resultPass: boolean;
  resultCause: Cause | null;
  resultErrorClasses: string[];
  postPassEdit: boolean;
  checkNumber: number;
  nextCheckNumber: number;
}

export interface RunAnalysis {
  finalPass: boolean;
  fixRounds: number;
  versions: number;
  checks: number;
  firstDraft: {
    pass: boolean;
    cause: Cause | null;
    primaryErrorClass: string | null;
    errorClasses: string[];
  } | null;
  rounds: RoundRecord[];
  finalCause: Cause | null;
  finalErrorClasses: string[];
  protocolNotes: string[];
}

interface Version {
  hash: string;
  entries: CheckLogEntry[];
}

export function analyzeRun(entries: CheckLogEntry[]): RunAnalysis {
  if (entries.length === 0) {
    return {
      finalPass: false,
      fixRounds: 0,
      versions: 0,
      checks: 0,
      firstDraft: null,
      rounds: [],
      finalCause: null,
      finalErrorClasses: [],
      protocolNotes: ["no-checks"],
    };
  }

  const versions: Version[] = [];
  for (const entry of entries) {
    const last = versions[versions.length - 1];
    if (last && last.hash === entry.solutionHash) {
      last.entries.push(entry);
    } else {
      versions.push({ hash: entry.solutionHash, entries: [entry] });
    }
  }

  const first = entries[0];
  const finalEntry = entries[entries.length - 1];
  const protocolNotes: string[] = [];

  for (const entry of entries) {
    if (entry.testsRestored) {
      protocolNotes.push(`tests-edited-restored@check-${entry.checkNumber}`);
    }
  }

  const rounds: RoundRecord[] = [];
  for (let k = 1; k < versions.length; k += 1) {
    const prior = versions[k - 1];
    const next = versions[k];
    const failing = [...prior.entries].reverse().find((e) => !e.pass);
    const resultEntry = next.entries[0];
    if (!failing) {
      // An edit after a passing check has no failing feedback behind it.
      // It is a protocol note, not a fix round.
      protocolNotes.push(`edit-after-pass@check-${resultEntry.checkNumber}`);
      continue;
    }
    const cause = failing.cause;
    const primaryErrorClass = failing.primaryErrorClass;
    const errorClasses = failing.errorClasses;
    let fixSuccess: boolean;
    if (resultEntry.pass) {
      fixSuccess = true;
    } else {
      const previous = new Set(errorClasses);
      fixSuccess =
        primaryErrorClass !== null &&
        !resultEntry.errorClasses.includes(primaryErrorClass) &&
        resultEntry.errorClasses.every((c) => previous.has(c));
    }
    rounds.push({
      round: rounds.length + 1,
      cause,
      primaryErrorClass,
      errorClasses,
      fixSuccess,
      resultPass: resultEntry.pass,
      resultCause: resultEntry.cause,
      resultErrorClasses: resultEntry.errorClasses,
      postPassEdit: false,
      checkNumber: failing.checkNumber,
      nextCheckNumber: resultEntry.checkNumber,
    });
  }

  return {
    finalPass: finalEntry.pass,
    fixRounds: rounds.length,
    versions: versions.length,
    checks: entries.length,
    firstDraft: {
      pass: first.pass,
      cause: first.cause,
      primaryErrorClass: first.primaryErrorClass,
      errorClasses: first.errorClasses,
    },
    rounds,
    finalCause: finalEntry.cause,
    finalErrorClasses: finalEntry.errorClasses,
    protocolNotes,
  };
}
