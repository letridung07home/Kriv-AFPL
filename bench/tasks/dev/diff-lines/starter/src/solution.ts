export interface DiffOp {
  kind: "equal" | "delete" | "insert";
  line: string;
}

export function diffLines(a: string[], b: string[]): DiffOp[] {
  void a;
  void b;
  return [];
}
