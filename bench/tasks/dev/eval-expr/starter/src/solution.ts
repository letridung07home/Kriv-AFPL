export type EvalResult =
  | { ok: true; value: number }
  | { ok: false; error: string };

export function evalExpr(input: string): EvalResult {
  return { ok: false, error: "not implemented" };
}
