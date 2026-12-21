export type RunResult =
  | { ok: true; output: string[]; vars: Record<string, number> }
  | { ok: false; error: string; line: number; output: string[]; vars: Record<string, number> };

export function runProgram(source: string): RunResult {
  void source;
  return { ok: true, output: [], vars: {} };
}
