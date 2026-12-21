export interface LedgerEvent {
  type: string;
  account: string;
  to?: string;
  amountCents: number;
  idempotencyKey?: string;
}

export type LedgerResult =
  | { ok: true; balances: Record<string, number>; applied: number; skippedDuplicates: number }
  | { ok: false; error: string; appliedSoFar: number };

export function runLedger(events: LedgerEvent[]): LedgerResult {
  void events;
  return { ok: true, balances: {}, applied: 0, skippedDuplicates: 0 };
}
