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

export function applyPatch(doc: JsonValue, ops: PatchOp[]): PatchResult {
  void ops;
  return { ok: true, value: doc };
}
